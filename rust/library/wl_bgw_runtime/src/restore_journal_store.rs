//! Durable single-writer BGW storage backend for the WLDE Desktop Bridge
//! write-ahead restoration journal.
//!
//! Every state transition (`Prepared`, `Applying`, `Committed`, `Restoring`,
//! `Restored`, `Aborted`, `Conflict`) is encoded as a CRC32-protected frame,
//! appended to the per-user log, and durably flushed (`FlushFileBuffers` via
//! `File::sync_all` on Windows) before the caller may execute the associated
//! native Shell/Explorer operation.

use std::collections::HashSet;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use wl_wlde::{
    decode_desktop_restore_ledger, encode_desktop_restore_record, plan_desktop_restore_recovery,
    DesktopRestoreJournalError, DesktopRestoreLedger, DesktopRestoreOperation,
    DesktopRestoreRecord, DesktopRestoreRecoveryAction, DesktopRestoreState,
    MAX_DESKTOP_RESTORE_JOURNAL_BYTES,
};

/// Errors returned by BGW's durable restoration-journal store.
#[derive(Debug)]
pub enum RestoreJournalStoreError {
    UnsupportedPlatform,
    LocalAppDataUnavailable,
    InvalidPath,
    UnsafeFileType,
    Io(std::io::Error),
    JournalCodec(DesktopRestoreJournalError),
}

impl fmt::Display for RestoreJournalStoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPlatform => {
                f.write_str("the per-user WLDE restoration journal is available only on Windows")
            }
            Self::LocalAppDataUnavailable => {
                f.write_str("Windows did not provide a valid per-user Local AppData directory")
            }
            Self::InvalidPath => f.write_str("the WLDE restoration journal path is invalid"),
            Self::UnsafeFileType => f.write_str(
                "the WLDE restoration journal path is not a regular file (symlinks and directories are rejected)",
            ),
            Self::Io(error) => write!(f, "WLDE restoration journal I/O failed: {error}"),
            Self::JournalCodec(error) => {
                write!(f, "WLDE restoration journal integrity check failed: {error}")
            }
        }
    }
}

impl std::error::Error for RestoreJournalStoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::JournalCodec(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for RestoreJournalStoreError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<DesktopRestoreJournalError> for RestoreJournalStoreError {
    fn from(value: DesktopRestoreJournalError) -> Self {
        Self::JournalCodec(value)
    }
}

/// Durable single-writer append-only restoration journal owned by BGW.
///
/// On Windows the underlying file is opened with exclusive share mode (`0`) and
/// flushed via `FlushFileBuffers` (`File::sync_all`) at every transaction
/// boundary. Missing files start empty; corrupt non-tail frames fail closed and
/// preserve the existing file intact.
#[derive(Debug)]
pub struct DesktopRestoreJournalStore {
    path: PathBuf,
    file: File,
    ledger: DesktopRestoreLedger,
    flushed_bytes: u64,
}

impl DesktopRestoreJournalStore {
    /// Opens or creates the per-user restoration journal under
    /// `%LOCALAPPDATA%\WinLook\WLDE\desktop-restore-journal.v1.log`.
    #[cfg(windows)]
    pub fn open_for_current_user() -> Result<Self, RestoreJournalStoreError> {
        let root = std::env::var_os("LOCALAPPDATA")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .ok_or(RestoreJournalStoreError::LocalAppDataUnavailable)?;
        Self::open_at_path(
            root.join("WinLook")
                .join("WLDE")
                .join("desktop-restore-journal.v1.log"),
        )
    }

    #[cfg(not(windows))]
    pub fn open_for_current_user() -> Result<Self, RestoreJournalStoreError> {
        Err(RestoreJournalStoreError::UnsupportedPlatform)
    }

    /// Opens or creates a single-writer restoration journal at `path`.
    pub fn open_at_path(path: impl Into<PathBuf>) -> Result<Self, RestoreJournalStoreError> {
        let path = path.into();
        let Some(parent) = path.parent() else {
            return Err(RestoreJournalStoreError::InvalidPath);
        };
        if path.file_name().is_none() {
            return Err(RestoreJournalStoreError::InvalidPath);
        }
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }

        // Fail closed if the target already exists as a symlink or directory.
        match fs::symlink_metadata(&path) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                    return Err(RestoreJournalStoreError::UnsafeFileType);
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(RestoreJournalStoreError::Io(error)),
        }

        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            // Single-writer exclusive access: reject concurrent readers/writers.
            options.share_mode(0);
        }
        let mut file = options.open(&path)?;

        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err(RestoreJournalStoreError::UnsafeFileType);
        }
        if metadata.len() > MAX_DESKTOP_RESTORE_JOURNAL_BYTES as u64 {
            return Err(RestoreJournalStoreError::JournalCodec(
                DesktopRestoreJournalError::JournalTooLarge,
            ));
        }

        let mut bytes = Vec::with_capacity(metadata.len() as usize);
        Read::by_ref(&mut file)
            .take((MAX_DESKTOP_RESTORE_JOURNAL_BYTES + 1) as u64)
            .read_to_end(&mut bytes)?;
        if bytes.len() > MAX_DESKTOP_RESTORE_JOURNAL_BYTES {
            return Err(RestoreJournalStoreError::JournalCodec(
                DesktopRestoreJournalError::JournalTooLarge,
            ));
        }

        let decoded = decode_desktop_restore_ledger(&bytes)?;
        let valid_bytes = decoded.valid_bytes() as u64;
        if decoded.has_incomplete_tail() {
            // Only truncate an incomplete final frame after validating the complete prefix.
            file.set_len(valid_bytes)?;
            file.sync_all()?;
        }
        file.seek(SeekFrom::Start(valid_bytes))?;

        Ok(Self {
            path,
            file,
            ledger: decoded.into_ledger(),
            flushed_bytes: valid_bytes,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn ledger(&self) -> &DesktopRestoreLedger {
        &self.ledger
    }

    pub fn flushed_bytes(&self) -> u64 {
        self.flushed_bytes
    }

    /// Durably appends and flushes a `Prepared` record before any native work begins.
    pub fn begin(
        &mut self,
        operation: DesktopRestoreOperation<'_>,
    ) -> Result<DesktopRestoreRecord, RestoreJournalStoreError> {
        let mut staged = self.ledger.clone();
        let record = staged.begin(operation)?.clone();
        self.append_and_flush(&record)?;
        self.ledger = staged;
        Ok(record)
    }

    /// Durably appends and flushes a legal state transition (`Applying`, `Committed`,
    /// `Restoring`, `Restored`, `Aborted`, or `Conflict`).
    pub fn transition(
        &mut self,
        transaction_id: &[u8; 16],
        next_state: DesktopRestoreState,
        observed_value: Option<&[u8]>,
        ownership_proven: bool,
    ) -> Result<DesktopRestoreRecord, RestoreJournalStoreError> {
        let mut staged = self.ledger.clone();
        let record = staged
            .transition(transaction_id, next_state, observed_value, ownership_proven)?
            .clone();
        self.append_and_flush(&record)?;
        self.ledger = staged;
        Ok(record)
    }

    /// Returns the latest record for every non-terminal transaction in reverse
    /// sequence order (reverse dependency order for safe restoration).
    pub fn unresolved_transactions(&self) -> Vec<&DesktopRestoreRecord> {
        let mut seen = HashSet::new();
        let mut unresolved = Vec::new();
        for record in self.ledger.records().iter().rev() {
            if !seen.insert(*record.transaction_id()) {
                continue;
            }
            if !matches!(
                record.state(),
                DesktopRestoreState::Restored
                    | DesktopRestoreState::Aborted
                    | DesktopRestoreState::Conflict
            ) {
                unresolved.push(record);
            }
        }
        unresolved
    }

    /// Computes the conservative recovery action for `transaction_id` given an
    /// adapter readback and ownership proof.
    pub fn plan_recovery(
        &self,
        transaction_id: &[u8; 16],
        observed_value: Option<&[u8]>,
        ownership_proven: bool,
    ) -> Result<DesktopRestoreRecoveryAction, RestoreJournalStoreError> {
        let record = self
            .ledger
            .latest_record(transaction_id)
            .ok_or(DesktopRestoreJournalError::UnknownTransaction)?;
        Ok(plan_desktop_restore_recovery(
            record,
            observed_value,
            ownership_proven,
        ))
    }

    fn append_and_flush(
        &mut self,
        record: &DesktopRestoreRecord,
    ) -> Result<(), RestoreJournalStoreError> {
        let frame = encode_desktop_restore_record(record)?;
        let next_len = self.flushed_bytes.checked_add(frame.len() as u64).ok_or(
            RestoreJournalStoreError::JournalCodec(DesktopRestoreJournalError::JournalTooLarge),
        )?;
        if next_len > MAX_DESKTOP_RESTORE_JOURNAL_BYTES as u64 {
            return Err(RestoreJournalStoreError::JournalCodec(
                DesktopRestoreJournalError::JournalTooLarge,
            ));
        }

        if let Err(error) = self
            .file
            .seek(SeekFrom::Start(self.flushed_bytes))
            .and_then(|_| self.file.write_all(&frame))
            .and_then(|_| self.file.sync_all())
        {
            // Roll back any partial un-flushed write back to the last durable frame.
            let _ = self.file.set_len(self.flushed_bytes);
            let _ = self.file.seek(SeekFrom::Start(self.flushed_bytes));
            return Err(RestoreJournalStoreError::Io(error));
        }

        self.flushed_bytes = next_len;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_journal_path(name: &str) -> PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir()
            .join(format!(
                "winlook-restore-journal-test-{}-{id}",
                std::process::id()
            ))
            .join(name)
    }

    fn tx_id(seed: u8) -> [u8; 16] {
        [seed; 16]
    }

    #[test]
    fn journal_store_persists_full_lifecycle_across_reopen() {
        let path = temp_journal_path("lifecycle.log");
        let tx = tx_id(1);
        {
            let mut store = DesktopRestoreJournalStore::open_at_path(&path).unwrap();
            let op = DesktopRestoreOperation::new(
                tx,
                1,
                1,
                "desktop.icon.visibility",
                b"visible",
                b"hidden",
                b"wl-token-1",
            );
            assert_eq!(
                store.begin(op).unwrap().state(),
                DesktopRestoreState::Prepared
            );
            assert_eq!(
                store
                    .transition(&tx, DesktopRestoreState::Applying, None, false)
                    .unwrap()
                    .state(),
                DesktopRestoreState::Applying
            );
            assert_eq!(
                store
                    .transition(&tx, DesktopRestoreState::Committed, Some(b"hidden"), true)
                    .unwrap()
                    .state(),
                DesktopRestoreState::Committed
            );
            assert_eq!(store.unresolved_transactions().len(), 1);
            assert_eq!(
                store
                    .transition(&tx, DesktopRestoreState::Restoring, Some(b"hidden"), true)
                    .unwrap()
                    .state(),
                DesktopRestoreState::Restoring
            );
            assert_eq!(
                store
                    .transition(&tx, DesktopRestoreState::Restored, Some(b"visible"), false)
                    .unwrap()
                    .state(),
                DesktopRestoreState::Restored
            );
            assert!(store.unresolved_transactions().is_empty());
        }

        let reopened = DesktopRestoreJournalStore::open_at_path(&path).unwrap();
        assert_eq!(reopened.ledger().records().len(), 5);
        assert_eq!(
            reopened.ledger().latest_record(&tx).unwrap().state(),
            DesktopRestoreState::Restored
        );
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn fault_injection_truncates_torn_tail_at_every_byte_offset_without_losing_prior_records() {
        let path = temp_journal_path("torn_tail.log");
        let tx = tx_id(2);
        let mut store = DesktopRestoreJournalStore::open_at_path(&path).unwrap();
        store
            .begin(DesktopRestoreOperation::new(
                tx,
                1,
                1,
                "desktop.icon.visibility",
                b"visible",
                b"hidden",
                b"wl-token-2",
            ))
            .unwrap();
        let applying = store
            .transition(&tx, DesktopRestoreState::Applying, None, false)
            .unwrap();
        let applying_frame = encode_desktop_restore_record(&applying).unwrap();
        let committed_preview = {
            let mut preview = store.ledger().clone();
            preview
                .transition(&tx, DesktopRestoreState::Committed, Some(b"hidden"), true)
                .unwrap()
                .clone()
        };
        let committed_frame = encode_desktop_restore_record(&committed_preview).unwrap();
        let base_bytes = fs::read(&path).unwrap();
        drop(store);

        // Simulate a power-loss crash at every byte boundary while appending the third frame.
        for cut in 1..committed_frame.len() {
            let mut corrupted = base_bytes.clone();
            corrupted.extend_from_slice(&committed_frame[..cut]);
            fs::write(&path, &corrupted).unwrap();

            let reopened = DesktopRestoreJournalStore::open_at_path(&path).unwrap();
            assert_eq!(reopened.flushed_bytes(), base_bytes.len() as u64);
            assert_eq!(reopened.ledger().records().len(), 2);
            assert_eq!(
                reopened.ledger().latest_record(&tx).unwrap().state(),
                DesktopRestoreState::Applying
            );
            assert_eq!(
                reopened.plan_recovery(&tx, Some(b"hidden"), true).unwrap(),
                DesktopRestoreRecoveryAction::RestoreOriginal
            );
            // Without ownership proof, recovery must refuse to restore and report Conflict.
            assert_eq!(
                reopened.plan_recovery(&tx, Some(b"hidden"), false).unwrap(),
                DesktopRestoreRecoveryAction::Conflict
            );
            assert_eq!(fs::read(&path).unwrap().len(), base_bytes.len());
        }
        assert!(!applying_frame.is_empty());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn fault_injection_fails_closed_on_checksum_corruption_and_preserves_file() {
        let path = temp_journal_path("corrupt_checksum.log");
        let tx = tx_id(3);
        let mut store = DesktopRestoreJournalStore::open_at_path(&path).unwrap();
        store
            .begin(DesktopRestoreOperation::new(
                tx,
                2,
                1,
                "desktop.group.proxy",
                b"off",
                b"on",
                b"wl-token-3",
            ))
            .unwrap();
        drop(store);

        let mut raw = fs::read(&path).unwrap();
        let mid = raw.len() / 2;
        raw[mid] ^= 0xFF;
        fs::write(&path, &raw).unwrap();

        let err = DesktopRestoreJournalStore::open_at_path(&path).unwrap_err();
        assert!(matches!(err, RestoreJournalStoreError::JournalCodec(_)));
        // Corrupt bytes must not be truncated or overwritten on open failure.
        assert_eq!(fs::read(&path).unwrap(), raw);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn reverse_dependency_order_and_idempotent_recovery_preserve_external_changes() {
        let path = temp_journal_path("reverse_order.log");
        let tx1 = tx_id(10);
        let tx2 = tx_id(11);
        let mut store = DesktopRestoreJournalStore::open_at_path(&path).unwrap();
        store
            .begin(DesktopRestoreOperation::new(
                tx1,
                1,
                1,
                "res.first",
                b"orig1",
                b"new1",
                b"own1",
            ))
            .unwrap();
        store
            .transition(&tx1, DesktopRestoreState::Applying, None, false)
            .unwrap();
        store
            .transition(&tx1, DesktopRestoreState::Committed, Some(b"new1"), true)
            .unwrap();

        store
            .begin(DesktopRestoreOperation::new(
                tx2,
                1,
                1,
                "res.second",
                b"orig2",
                b"new2",
                b"own2",
            ))
            .unwrap();
        // Leave tx2 in Prepared (crash before native apply started).

        let unresolved = store.unresolved_transactions();
        assert_eq!(unresolved.len(), 2);
        assert_eq!(unresolved[0].transaction_id(), &tx2);
        assert_eq!(unresolved[1].transaction_id(), &tx1);

        // tx2 was Prepared -> AbortPrepared.
        assert_eq!(
            store.plan_recovery(&tx2, None, false).unwrap(),
            DesktopRestoreRecoveryAction::AbortPrepared
        );
        store
            .transition(&tx2, DesktopRestoreState::Aborted, None, false)
            .unwrap();

        // tx1 observed externally modified value -> Conflict (never overwrites user state).
        assert_eq!(
            store
                .plan_recovery(&tx1, Some(b"user-changed"), true)
                .unwrap(),
            DesktopRestoreRecoveryAction::Conflict
        );
        store
            .transition(&tx1, DesktopRestoreState::Conflict, None, false)
            .unwrap();
        assert!(store.unresolved_transactions().is_empty());

        // Reopening remains terminal and idempotent.
        let reopened = DesktopRestoreJournalStore::open_at_path(&path).unwrap();
        assert!(reopened.unresolved_transactions().is_empty());
        assert_eq!(
            reopened
                .plan_recovery(&tx1, Some(b"user-changed"), true)
                .unwrap(),
            DesktopRestoreRecoveryAction::Conflict
        );
        assert_eq!(
            reopened.plan_recovery(&tx2, None, false).unwrap(),
            DesktopRestoreRecoveryAction::NoAction
        );
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_journal_target() {
        let dir = temp_journal_path("symlink_check");
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("real.log");
        fs::write(&target, b"").unwrap();
        let link = dir.join("journal.log");
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let err = DesktopRestoreJournalStore::open_at_path(&link).unwrap_err();
        assert!(matches!(err, RestoreJournalStoreError::UnsafeFileType));
        let _ = fs::remove_dir_all(&dir);
    }
}
