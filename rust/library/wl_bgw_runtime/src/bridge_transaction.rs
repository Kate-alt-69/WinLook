//! M4 adapter contract and write-ahead transaction runner backed by BGW's
//! durable single-writer restoration journal (`DesktopRestoreJournalStore`).
//!
//! Every native mutation adapter must implement capture, apply, inspect (with
//! explicit ownership proof), and idempotent restore. Mutations cannot proceed
//! unless `Prepared` and `Applying` transitions are durably flushed first.

use std::fmt;

use wl_wlde::{DesktopRestoreOperation, DesktopRestoreRecoveryAction, DesktopRestoreState};

use crate::{DesktopRestoreJournalStore, RestoreJournalStoreError};

/// Initial state and ownership proof captured before a mutation begins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdapterCapturedState {
    pub original_value: Vec<u8>,
    pub ownership_proof: Vec<u8>,
}

/// Current live state observed by the adapter during verification or recovery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdapterObservedState {
    pub current_value: Vec<u8>,
    pub ownership_proven: bool,
}

/// Allowlisted per-generation Desktop Bridge adapter contract (M4).
pub trait DesktopBridgeAdapter {
    fn adapter_id(&self) -> u16;
    fn adapter_version(&self) -> u16;

    /// Captures the original OS/Shell state and an adapter ownership token.
    fn capture(&self, resource_id: &str) -> Result<AdapterCapturedState, String>;

    /// Applies one reversible mutation after `Applying` is durably flushed.
    fn apply(
        &mut self,
        resource_id: &str,
        desired_value: &[u8],
        ownership_proof: &[u8],
    ) -> Result<(), String>;

    /// Reads back current state and proves whether WinLook owns the mutation.
    fn inspect(
        &self,
        resource_id: &str,
        ownership_proof: &[u8],
    ) -> Result<AdapterObservedState, String>;

    /// Idempotently restores `original_value` when ownership is proven.
    fn restore(
        &mut self,
        resource_id: &str,
        original_value: &[u8],
        ownership_proof: &[u8],
    ) -> Result<(), String>;
}

/// Outcome of executing or reconciling one write-ahead bridge transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BridgeTransactionOutcome {
    Committed,
    Restored,
    Aborted,
    Conflict,
    KeptApplied,
    NoAction,
}

/// Errors returned while running a journal-backed bridge transaction.
#[derive(Debug)]
pub enum BridgeTransactionError {
    Journal(RestoreJournalStoreError),
    Adapter(String),
}

impl fmt::Display for BridgeTransactionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Journal(error) => write!(f, "restoration journal error: {error}"),
            Self::Adapter(message) => write!(f, "desktop bridge adapter error: {message}"),
        }
    }
}

impl std::error::Error for BridgeTransactionError {}

impl From<RestoreJournalStoreError> for BridgeTransactionError {
    fn from(value: RestoreJournalStoreError) -> Self {
        Self::Journal(value)
    }
}

/// Executes M4 adapter mutations and M6-safe startup reconciliation against
/// `DesktopRestoreJournalStore`.
pub struct DesktopBridgeTransactionRunner;

impl DesktopBridgeTransactionRunner {
    /// Runs the full 7-step write-ahead transaction protocol:
    /// capture -> flush `Prepared` -> flush `Applying` -> apply -> inspect ->
    /// flush `Committed` (or `Aborted` / `Conflict` if readback mismatches).
    pub fn apply_transaction<A: DesktopBridgeAdapter>(
        journal: &mut DesktopRestoreJournalStore,
        adapter: &mut A,
        transaction_id: [u8; 16],
        resource_id: &str,
        desired_value: &[u8],
    ) -> Result<BridgeTransactionOutcome, BridgeTransactionError> {
        let captured = adapter
            .capture(resource_id)
            .map_err(BridgeTransactionError::Adapter)?;
        let operation = DesktopRestoreOperation::new(
            transaction_id,
            adapter.adapter_id(),
            adapter.adapter_version(),
            resource_id,
            &captured.original_value,
            desired_value,
            &captured.ownership_proof,
        );
        journal.begin(operation)?;
        journal.transition(&transaction_id, DesktopRestoreState::Applying, None, false)?;

        let apply_result = adapter.apply(resource_id, desired_value, &captured.ownership_proof);
        let observed = adapter
            .inspect(resource_id, &captured.ownership_proof)
            .map_err(BridgeTransactionError::Adapter)?;

        if apply_result.is_ok()
            && observed.current_value == desired_value
            && observed.ownership_proven
        {
            journal.transition(
                &transaction_id,
                DesktopRestoreState::Committed,
                Some(&observed.current_value),
                true,
            )?;
            return Ok(BridgeTransactionOutcome::Committed);
        }

        if observed.current_value == captured.original_value {
            journal.transition(
                &transaction_id,
                DesktopRestoreState::Aborted,
                Some(&observed.current_value),
                false,
            )?;
            return Ok(BridgeTransactionOutcome::Aborted);
        }

        journal.transition(&transaction_id, DesktopRestoreState::Conflict, None, false)?;
        Ok(BridgeTransactionOutcome::Conflict)
    }

    /// Reconciles or restores a single transaction based on `plan_recovery`.
    /// When `restore_committed` is true, `Committed` transactions with proven
    /// ownership are restored to their original value; otherwise they return
    /// `KeptApplied`.
    pub fn reconcile_transaction<A: DesktopBridgeAdapter>(
        journal: &mut DesktopRestoreJournalStore,
        adapter: &mut A,
        transaction_id: &[u8; 16],
        restore_committed: bool,
    ) -> Result<BridgeTransactionOutcome, BridgeTransactionError> {
        let record = journal
            .ledger()
            .latest_record(transaction_id)
            .cloned()
            .ok_or_else(|| {
                BridgeTransactionError::Journal(RestoreJournalStoreError::JournalCodec(
                    wl_wlde::DesktopRestoreJournalError::UnknownTransaction,
                ))
            })?;

        if record.adapter_id() != adapter.adapter_id()
            || record.adapter_version() != adapter.adapter_version()
        {
            journal.transition(transaction_id, DesktopRestoreState::Conflict, None, false)?;
            return Ok(BridgeTransactionOutcome::Conflict);
        }

        let observed = match record.state() {
            DesktopRestoreState::Prepared
            | DesktopRestoreState::Restored
            | DesktopRestoreState::Aborted
            | DesktopRestoreState::Conflict => None,
            DesktopRestoreState::Applying
            | DesktopRestoreState::Committed
            | DesktopRestoreState::Restoring => Some(
                adapter
                    .inspect(record.resource_id(), record.ownership_proof())
                    .map_err(BridgeTransactionError::Adapter)?,
            ),
        };

        let (observed_bytes, ownership_proven) = match observed.as_ref() {
            Some(state) => (Some(state.current_value.as_slice()), state.ownership_proven),
            None => (None, false),
        };

        match journal.plan_recovery(transaction_id, observed_bytes, ownership_proven)? {
            DesktopRestoreRecoveryAction::AbortPrepared => {
                journal.transition(transaction_id, DesktopRestoreState::Aborted, None, false)?;
                Ok(BridgeTransactionOutcome::Aborted)
            }
            DesktopRestoreRecoveryAction::AbortUnapplied => {
                journal.transition(
                    transaction_id,
                    DesktopRestoreState::Aborted,
                    Some(record.original_value()),
                    false,
                )?;
                Ok(BridgeTransactionOutcome::Aborted)
            }
            DesktopRestoreRecoveryAction::KeepApplied if !restore_committed => {
                Ok(BridgeTransactionOutcome::KeptApplied)
            }
            DesktopRestoreRecoveryAction::KeepApplied
            | DesktopRestoreRecoveryAction::RestoreOriginal
            | DesktopRestoreRecoveryAction::RetryRestore => {
                if record.state() != DesktopRestoreState::Restoring {
                    journal.transition(
                        transaction_id,
                        DesktopRestoreState::Restoring,
                        Some(record.applied_value()),
                        true,
                    )?;
                }
                adapter
                    .restore(
                        record.resource_id(),
                        record.original_value(),
                        record.ownership_proof(),
                    )
                    .map_err(BridgeTransactionError::Adapter)?;
                let post_restore = adapter
                    .inspect(record.resource_id(), record.ownership_proof())
                    .map_err(BridgeTransactionError::Adapter)?;
                if post_restore.current_value == record.original_value() {
                    journal.transition(
                        transaction_id,
                        DesktopRestoreState::Restored,
                        Some(&post_restore.current_value),
                        false,
                    )?;
                    Ok(BridgeTransactionOutcome::Restored)
                } else {
                    journal.transition(
                        transaction_id,
                        DesktopRestoreState::Conflict,
                        None,
                        false,
                    )?;
                    Ok(BridgeTransactionOutcome::Conflict)
                }
            }
            DesktopRestoreRecoveryAction::MarkRestored => {
                journal.transition(
                    transaction_id,
                    DesktopRestoreState::Restored,
                    Some(record.original_value()),
                    false,
                )?;
                Ok(BridgeTransactionOutcome::Restored)
            }
            DesktopRestoreRecoveryAction::Conflict => {
                if record.state() != DesktopRestoreState::Conflict {
                    journal.transition(
                        transaction_id,
                        DesktopRestoreState::Conflict,
                        None,
                        false,
                    )?;
                }
                Ok(BridgeTransactionOutcome::Conflict)
            }
            DesktopRestoreRecoveryAction::NoAction => Ok(BridgeTransactionOutcome::NoAction),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_journal(name: &str) -> PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir()
            .join(format!(
                "winlook-bridge-tx-test-{}-{id}",
                std::process::id()
            ))
            .join(name)
    }

    struct MockAdapter {
        values: HashMap<String, Vec<u8>>,
        owners: HashMap<String, Vec<u8>>,
        fail_apply: bool,
    }

    impl MockAdapter {
        fn new(resource_id: &str, initial: &[u8]) -> Self {
            let mut values = HashMap::new();
            values.insert(resource_id.to_owned(), initial.to_vec());
            Self {
                values,
                owners: HashMap::new(),
                fail_apply: false,
            }
        }
    }

    impl DesktopBridgeAdapter for MockAdapter {
        fn adapter_id(&self) -> u16 {
            1
        }

        fn adapter_version(&self) -> u16 {
            1
        }

        fn capture(&self, resource_id: &str) -> Result<AdapterCapturedState, String> {
            let original_value = self
                .values
                .get(resource_id)
                .ok_or_else(|| "missing resource".to_owned())?
                .clone();
            Ok(AdapterCapturedState {
                original_value,
                ownership_proof: b"wl-owner-v1".to_vec(),
            })
        }

        fn apply(
            &mut self,
            resource_id: &str,
            desired_value: &[u8],
            ownership_proof: &[u8],
        ) -> Result<(), String> {
            if self.fail_apply {
                return Err("simulated apply failure".to_owned());
            }
            self.values
                .insert(resource_id.to_owned(), desired_value.to_vec());
            self.owners
                .insert(resource_id.to_owned(), ownership_proof.to_vec());
            Ok(())
        }

        fn inspect(
            &self,
            resource_id: &str,
            ownership_proof: &[u8],
        ) -> Result<AdapterObservedState, String> {
            let current_value = self
                .values
                .get(resource_id)
                .ok_or_else(|| "missing resource".to_owned())?
                .clone();
            let ownership_proven = self
                .owners
                .get(resource_id)
                .is_some_and(|owner| owner.as_slice() == ownership_proof);
            Ok(AdapterObservedState {
                current_value,
                ownership_proven,
            })
        }

        fn restore(
            &mut self,
            resource_id: &str,
            original_value: &[u8],
            _ownership_proof: &[u8],
        ) -> Result<(), String> {
            self.values
                .insert(resource_id.to_owned(), original_value.to_vec());
            self.owners.remove(resource_id);
            Ok(())
        }
    }

    #[test]
    fn write_ahead_apply_and_restore_lifecycle_succeeds() {
        let path = temp_journal("apply_restore.log");
        let mut journal = DesktopRestoreJournalStore::open_at_path(&path).unwrap();
        let mut adapter = MockAdapter::new("desktop.icons", b"shown");
        let tx = [7u8; 16];

        let outcome = DesktopBridgeTransactionRunner::apply_transaction(
            &mut journal,
            &mut adapter,
            tx,
            "desktop.icons",
            b"hidden",
        )
        .unwrap();
        assert_eq!(outcome, BridgeTransactionOutcome::Committed);
        assert_eq!(adapter.values["desktop.icons"], b"hidden");

        let kept = DesktopBridgeTransactionRunner::reconcile_transaction(
            &mut journal,
            &mut adapter,
            &tx,
            false,
        )
        .unwrap();
        assert_eq!(kept, BridgeTransactionOutcome::KeptApplied);

        let restored = DesktopBridgeTransactionRunner::reconcile_transaction(
            &mut journal,
            &mut adapter,
            &tx,
            true,
        )
        .unwrap();
        assert_eq!(restored, BridgeTransactionOutcome::Restored);
        assert_eq!(adapter.values["desktop.icons"], b"shown");
        assert!(journal.unresolved_transactions().is_empty());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn external_modification_produces_conflict_without_overwriting_user_state() {
        let path = temp_journal("external_conflict.log");
        let mut journal = DesktopRestoreJournalStore::open_at_path(&path).unwrap();
        let mut adapter = MockAdapter::new("desktop.icons", b"shown");
        let tx = [8u8; 16];

        DesktopBridgeTransactionRunner::apply_transaction(
            &mut journal,
            &mut adapter,
            tx,
            "desktop.icons",
            b"hidden",
        )
        .unwrap();

        // Simulate user or third-party app changing the desktop state externally.
        adapter
            .values
            .insert("desktop.icons".to_owned(), b"custom-third-party".to_vec());

        let outcome = DesktopBridgeTransactionRunner::reconcile_transaction(
            &mut journal,
            &mut adapter,
            &tx,
            true,
        )
        .unwrap();
        assert_eq!(outcome, BridgeTransactionOutcome::Conflict);
        assert_eq!(adapter.values["desktop.icons"], b"custom-third-party");
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn failed_apply_without_side_effect_aborts_cleanly() {
        let path = temp_journal("failed_apply.log");
        let mut journal = DesktopRestoreJournalStore::open_at_path(&path).unwrap();
        let mut adapter = MockAdapter::new("desktop.icons", b"shown");
        adapter.fail_apply = true;
        let tx = [9u8; 16];

        let outcome = DesktopBridgeTransactionRunner::apply_transaction(
            &mut journal,
            &mut adapter,
            tx,
            "desktop.icons",
            b"hidden",
        )
        .unwrap();
        assert_eq!(outcome, BridgeTransactionOutcome::Aborted);
        assert_eq!(adapter.values["desktop.icons"], b"shown");
        assert!(journal.unresolved_transactions().is_empty());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
