//! Initial BGW runtime host loop.
//!
//! The current runtime slice owns Explorer host monitoring, bounded Desktop
//! inventory refresh, validated local WLDE state loading and a dedicated
//! out-of-context WinEvent native window-event observer. WLDE's ExplorerBrowser STA
//! remains separate from BGW's native event-pump thread.

use std::fmt;
#[cfg(windows)]
use std::thread;
#[cfg(windows)]
use std::time::{Duration, Instant};

mod bridge_transaction;
#[cfg(any(windows, test))]
#[allow(dead_code)]
mod desktop_icon_pipeline;
#[cfg(windows)]
mod desktop_namespace_worker;
#[cfg(windows)]
mod desktop_sta;
mod desktop_store;
#[cfg(windows)]
mod desktop_view_worker;
#[cfg(any(windows, test))]
mod event_router;
mod native_event_pump;
mod restore_journal_store;
pub use bridge_transaction::{
    AdapterCapturedState, AdapterObservedState, BridgeTransactionError, BridgeTransactionOutcome,
    DesktopBridgeAdapter, DesktopBridgeTransactionRunner,
};
pub use desktop_store::{
    DesktopItemIdentityRecord, DesktopStateSnapshot, DesktopStateStore, DesktopStateStoreError,
};
pub use restore_journal_store::{DesktopRestoreJournalStore, RestoreJournalStoreError};

#[cfg(windows)]
use desktop_icon_pipeline::{DesktopIconContext, DesktopIconPipeline};
#[cfg(windows)]
use desktop_namespace_worker::{DesktopNamespaceWorker, DesktopNamespaceWorkerPoll};
#[cfg(windows)]
use desktop_view_worker::{DesktopViewWorker, DesktopViewWorkerPoll};
#[cfg(windows)]
use event_router::{EventKindFilter, EventMailbox, EventRouter, DEFAULT_EVENT_MAILBOX_CAPACITY};
#[cfg(windows)]
use native_event_pump::NativeEventPump;
#[cfg(windows)]
use wl_traton::{TranslationProvider, WinEventCategory};
#[cfg(windows)]
use wl_wlde::DesktopItemKind;
#[cfg(windows)]
use wl_wlde_win32::{
    enumerate_desktop_items, enumerate_monitors, is_same_desktop_host, monitor_desktop_host,
    watch_desktop_folders, DesktopFolder, DesktopInventoryItem, DesktopInventoryWaitResult,
    DesktopInventoryWakeSignal, DesktopNamespaceItemKind, DesktopViewSnapshot,
};

#[cfg(windows)]
fn load_desktop_state(
    store: &DesktopStateStore,
    inventory: &[DesktopInventoryItem],
) -> Result<Option<DesktopStateSnapshot>, String> {
    let topology =
        enumerate_monitors().map_err(|error| format!("monitor topology unavailable: {error}"))?;
    let identities = DesktopItemIdentityRecord::from_inventory(inventory);
    store
        .load(&identities, &topology)
        .map_err(|error| error.to_string())
}

#[cfg(windows)]
const DESKTOP_HOST_RECHECK_INTERVAL: Duration = Duration::from_secs(5);
#[cfg(windows)]
const DESKTOP_ICON_POLL_INTERVAL: Duration = Duration::from_millis(250);
#[cfg(windows)]
const DESKTOP_NAMESPACE_REFRESH_INTERVAL: Duration = Duration::from_secs(30);
#[cfg(windows)]
const SHELL_UNAVAILABLE_RETRY_INTERVAL: Duration = Duration::from_secs(2);

/// Errors that prevent BGW from running on the current platform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BgwRuntimeError {
    UnsupportedPlatform,
}

impl fmt::Display for BgwRuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPlatform => {
                f.write_str("the initial BGW Explorer host monitor requires Windows")
            }
        }
    }
}

impl std::error::Error for BgwRuntimeError {}

/// Starts BGW's low-overhead Explorer desktop-host monitor.
///
/// The loop sleeps on the Explorer process handle while the Shell is healthy.
/// It revalidates the Shell window owner every five seconds to catch a desktop
/// host change that does not terminate the original process. When no compatible
/// Explorer desktop is available, it retries discovery every two seconds.
#[cfg(windows)]
pub fn run() -> Result<(), BgwRuntimeError> {
    run_windows()
}

/// The current BGW runtime is Windows-only. Non-Windows hosts fail explicitly.
#[cfg(not(windows))]
pub fn run() -> Result<(), BgwRuntimeError> {
    Err(BgwRuntimeError::UnsupportedPlatform)
}

#[cfg(windows)]
fn verify_current_desktop_host(
    monitor: &wl_wlde_win32::DesktopHostMonitor,
    identity: &wl_wlde_win32::DesktopHostIdentity,
) -> Result<(), String> {
    if monitor
        .wait_for_exit(Duration::ZERO)
        .map_err(|error| format!("could not verify the Explorer process handle: {error}"))?
    {
        return Err("the Explorer desktop process exited during taskbar discovery".to_owned());
    }

    if !is_same_desktop_host(identity)
        .map_err(|error| format!("the Explorer desktop host could not be revalidated: {error}"))?
    {
        return Err(
            "the Explorer desktop host generation changed during taskbar discovery".to_owned(),
        );
    }

    Ok(())
}

#[cfg(windows)]
fn poll_native_window_events(
    pump: &mut Option<NativeEventPump>,
    wake_signal: Option<&DesktopInventoryWakeSignal>,
    target: Option<&wl_traton::WindowsTarget>,
    event_clock: &Instant,
    queue: &mut wl_traton::BoundedEventQueue,
    event_router: &mut EventRouter,
    diagnostic_receiver: &EventMailbox,
    pending_batches: &mut u64,
    pending_full_mailboxes: &mut u64,
    pending_disconnected_subscribers: &mut u64,
    last_report: &mut Instant,
) {
    if let (Some(pump), Some(target)) = (pump.as_ref(), target) {
        let pending = pump.take_pending_events();
        for category in WinEventCategory::ALL {
            if pending & category.bit() == 0 {
                continue;
            }
            let kind = category.event_kind();
            let event = wl_traton::TratonEvent {
                kind,
                target_selector: target.release_selector().to_owned(),
                provider_id: "traton.winevent.desktop".to_owned(),
                monotonic_timestamp_ns: event_clock.elapsed().as_nanos().min(u128::from(u64::MAX))
                    as u64,
                generation: 1,
                object: None,
                payload: wl_traton::TratonEventPayload::None,
            };
            match queue.push(event) {
                Ok(wl_traton::EventQueuePushResult::Queued) => {
                    if let Some(queued) = queue.pop() {
                        match event_router.publish(queued) {
                            Ok(report) => {
                                *pending_full_mailboxes = pending_full_mailboxes
                                    .saturating_add(report.full_mailboxes as u64);
                                *pending_disconnected_subscribers =
                                    pending_disconnected_subscribers
                                        .saturating_add(report.disconnected_subscribers as u64);
                            }
                            Err(error) => report_status(&format!(
                                "Traton event router rejected an invalid envelope: {error}"
                            )),
                        }
                    }
                }
                Ok(result) => report_status(&format!(
                    "Traton native window event was not queued: {result:?}"
                )),
                Err(error) => report_status(&format!(
                    "Traton native window event validation failed: {error}"
                )),
            }
        }
    }

    while diagnostic_receiver.try_recv().is_ok() {
        *pending_batches = pending_batches.saturating_add(1);
    }
    // The diagnostics consumer has no state to resynchronize. Feature-owner
    // mailboxes must inspect this counter and refresh their snapshot on loss.
    let _ = diagnostic_receiver.take_dropped_events();

    if pump.as_ref().is_some_and(|pump| !pump.is_running()) {
        let failure_code = pump.as_ref().and_then(NativeEventPump::failure_code);
        pump.take();
        report_status(&format!(
            "Traton native WinEvent pump exited unexpectedly (wait/error={}); attempting restart",
            failure_code.map_or_else(|| "unknown".to_owned(), |code| format!("{code:#x}"))
        ));
        *pump = Some(match NativeEventPump::start(wake_signal.cloned()) {
            Ok(pump) => {
                report_status("Traton native WinEvent pump restarted");
                pump
            }
            Err(error) => {
                report_status(&format!(
                    "Traton native WinEvent pump restart failed: {error}"
                ));
                return;
            }
        });
    }

    if last_report.elapsed() >= Duration::from_secs(30) {
        if *pending_batches != 0 {
            report_status(&format!(
                "Traton native window-event category signals delivered to BGW diagnostics: {}; window identity is not exposed by this observer",
                *pending_batches
            ));
            *pending_batches = 0;
        }
        if *pending_full_mailboxes != 0 {
            report_status(&format!(
                "Traton event router encountered {} full subscriber mailbox delivery/deliveries",
                *pending_full_mailboxes
            ));
            *pending_full_mailboxes = 0;
        }
        if *pending_disconnected_subscribers != 0 {
            report_status(&format!(
                "Traton event router removed {} disconnected subscriber(s)",
                *pending_disconnected_subscribers
            ));
            *pending_disconnected_subscribers = 0;
        }
        *last_report = Instant::now();
    }
}

#[cfg(windows)]
fn run_windows() -> Result<(), BgwRuntimeError> {
    let windows_target = match wl_traton::WindowsTarget::detect() {
        Ok(target) => {
            let ubr = target
                .update_build_revision()
                .map(|value| value.to_string())
                .unwrap_or_else(|| "unknown".to_owned());
            let edition = target.edition().unwrap_or("unknown");
            report_status(&format!(
                "Traton target: release={} build={}.{} edition={} process-arch={} native-arch={} session={}",
                target.release_selector(),
                target.build_number(),
                ubr,
                edition,
                target.process_architecture(),
                target.system_architecture(),
                target.session_id()
            ));
            Some(target)
        }
        Err(error) => {
            report_status(&format!(
                "Traton target discovery unavailable; native integrations remain gated: {error}"
            ));
            None
        }
    };

    let native_event_wake_signal = if windows_target.is_some() {
        match DesktopInventoryWakeSignal::new() {
            Ok(signal) => Some(signal),
            Err(error) => {
                report_status(&format!(
                    "BGW native-event wake signal unavailable; using the regular maintenance wait: {error}"
                ));
                None
            }
        }
    } else {
        None
    };
    let mut event_pump = if windows_target.is_some() {
        match NativeEventPump::start(native_event_wake_signal.clone()) {
            Ok(pump) => {
                report_status(
                    "Traton native window-event observer started on a dedicated BGW message-pump thread",
                );
                Some(pump)
            }
            Err(error) => {
                report_status(&format!(
                    "Traton native window-event observer unavailable; continuing without native window events: {error}"
                ));
                None
            }
        }
    } else {
        report_status(
            "Traton native window-event observer skipped because the Windows target could not be verified",
        );
        None
    };
    let mut traton_events = wl_traton::BoundedEventQueue::standard(1);
    let mut event_router = EventRouter::new();
    let diagnostic_filter = EventKindFilter::only(
        WinEventCategory::ALL
            .into_iter()
            .map(|category| category.event_kind()),
    )
    .expect("the native WinEvent observer has at least one category");
    let diagnostic_receiver = event_router
        .subscribe(
            "bgw.diagnostics",
            diagnostic_filter,
            DEFAULT_EVENT_MAILBOX_CAPACITY,
        )
        .expect("the built-in BGW diagnostics subscription is valid");
    report_status(&format!(
        "Traton event router initialized with {} bounded subscriber mailbox",
        event_router.subscriber_count()
    ));
    let event_clock = Instant::now();
    let mut native_window_event_batches = 0_u64;
    let mut native_event_full_mailboxes = 0_u64;
    let mut native_event_disconnected_subscribers = 0_u64;
    let mut last_native_event_report = Instant::now();

    let mut waiting_for_shell_logged = false;
    let _restore_journal_store = match DesktopRestoreJournalStore::open_for_current_user() {
        Ok(store) => {
            let unresolved = store.unresolved_transactions().len();
            report_status(&format!(
                "WLDE durable restoration journal verified ({} record(s), {} unresolved); native desktop remains unchanged",
                store.ledger().records().len(),
                unresolved
            ));
            Some(store)
        }
        Err(error) => {
            report_status(&format!(
                "WLDE durable restoration journal unavailable or corrupt; native mutations remain disabled: {error}"
            ));
            None
        }
    };
    let desktop_state_store = match DesktopStateStore::for_current_user() {
        Ok(store) => Some(store),
        Err(error) => {
            report_status(&format!(
                "WLDE local Group/layout persistence unavailable; native desktop remains unchanged: {error}"
            ));
            None
        }
    };
    let mut desktop_icon_pipeline = match DesktopIconPipeline::new(DesktopIconContext::initial_bgw())
    {
        Ok(pipeline) => Some(pipeline),
        Err(error) => {
            report_status(&format!(
                "WLDE Shell icon worker unavailable; the native desktop remains unchanged: {error}"
            ));
            None
        }
    };
    let mut desktop_namespace_worker = match DesktopNamespaceWorker::new() {
        Ok(worker) => Some(worker),
        Err(error) => {
            report_status(&format!(
                "WLDE Shell Desktop worker unavailable; virtual Desktop items and live view status will be unavailable: {error}"
            ));
            None
        }
    };
    let mut desktop_view_worker = match DesktopViewWorker::new() {
        Ok(worker) => Some(worker),
        Err(error) => {
            report_status(&format!(
                "WLDE live Desktop view probe worker unavailable; native presentation remains unchanged: {error}"
            ));
            None
        }
    };
    let mut host_generation = 0u64;

    loop {
        poll_native_window_events(
            &mut event_pump,
            native_event_wake_signal.as_ref(),
            windows_target.as_ref(),
            &event_clock,
            &mut traton_events,
            &mut event_router,
            &diagnostic_receiver,
            &mut native_window_event_batches,
            &mut native_event_full_mailboxes,
            &mut native_event_disconnected_subscribers,
            &mut last_native_event_report,
        );
        let monitor = match monitor_desktop_host() {
            Ok(monitor) => monitor,
            Err(error) => {
                if !waiting_for_shell_logged {
                    report_status(&format!(
                        "waiting for an Explorer-owned desktop in this user session: {error}"
                    ));
                    waiting_for_shell_logged = true;
                }
                match native_event_wake_signal.as_ref() {
                    Some(signal) => {
                        if let Err(error) = signal.wait_timeout(SHELL_UNAVAILABLE_RETRY_INTERVAL) {
                            report_status(&format!(
                                "BGW native-event wake wait failed; falling back to sleep: {error}"
                            ));
                            thread::sleep(SHELL_UNAVAILABLE_RETRY_INTERVAL);
                        }
                    }
                    None => thread::sleep(SHELL_UNAVAILABLE_RETRY_INTERVAL),
                }
                poll_native_window_events(
                    &mut event_pump,
                    native_event_wake_signal.as_ref(),
                    windows_target.as_ref(),
                    &event_clock,
                    &mut traton_events,
                    &mut event_router,
                    &diagnostic_receiver,
                    &mut native_window_event_batches,
                    &mut native_event_full_mailboxes,
                    &mut native_event_disconnected_subscribers,
                    &mut last_native_event_report,
                );
                continue;
            }
        };

        waiting_for_shell_logged = false;
        let identity = monitor.identity().clone();
        host_generation = host_generation.wrapping_add(1).max(1);
        let current_host_generation = host_generation;
        if let Some(worker) = desktop_namespace_worker.as_mut() {
            if worker.request_refresh(current_host_generation) {
                report_status("WLDE queued a read-only Shell Desktop namespace snapshot");
            }
        }
        if let Some(worker) = desktop_view_worker.as_mut() {
            if worker.request_probe(current_host_generation, identity.clone()) {
                report_status("WLDE queued a read-only live Desktop view probe");
            }
        }
        report_status(&format!(
            "WLDE desktop host attached: explorer.exe pid={} session={} created={} image={}",
            identity.process_id(),
            identity.session_id(),
            identity.creation_time_100ns(),
            identity.image_path().display()
        ));

        if let Some(target) = windows_target.as_ref() {
            if target.build_number() == 19_045 {
                let provider = wl_traton::Win10_22H2TaskbarDiscoveryProvider::new(
                    target.clone(),
                    identity.process_id(),
                );
                let discovery_result: Result<i64, String> = (|| {
                    verify_current_desktop_host(&monitor, &identity)?;

                    let mut capabilities = wl_traton::CapabilitySet::new();
                    capabilities
                        .set(
                            wl_traton::TASKBAR_WINDOW_DISCOVERY_CAPABILITY_ID,
                            wl_traton::CapabilityRecord {
                                status: provider.probe(target),
                                provider_id: Some(provider.descriptor().id.clone()),
                                reason: Some(
                                    "read-only Shell window discovery; item-level taskbar data is not included"
                                        .to_owned(),
                                ),
                            },
                        )
                        .map_err(|error| error.to_string())?;
                    let path = wl_traton::NamespacePath::parse(
                        "windows.10-22h2.shell.taskbar.windows.count",
                    )
                    .map_err(|error| error.to_string())?;
                    let registry = wl_traton::ObjectRegistry::standard();
                    let operation = registry
                        .validate(
                            &path,
                            wl_traton::OperationAction::Read,
                            None,
                            target,
                            &capabilities,
                            false,
                        )
                        .map_err(|error| error.to_string())?;
                    let catalog = wl_traton::ProviderCatalog::standard();
                    let candidate_selected = catalog
                        .candidates(&operation, target, false)
                        .iter()
                        .any(|candidate| candidate.id == provider.descriptor().id);
                    if !candidate_selected {
                        return Err("no compatible Traton taskbar provider was selected".to_owned());
                    }
                    let count = match provider
                        .read(&operation)
                        .map_err(|error| error.to_string())?
                    {
                        wl_traton::PropertyValue::Integer(count) => count,
                        _ => {
                            return Err(
                                "Traton taskbar provider returned an unexpected value type"
                                    .to_owned(),
                            );
                        }
                    };

                    verify_current_desktop_host(&monitor, &identity)?;
                    Ok(count)
                })();
                match discovery_result {
                    Ok(count) => report_status(&format!(
                        "Traton read-only taskbar snapshot: {count} Explorer-owned window(s)"
                    )),
                    Err(error) => report_status(&format!(
                        "Traton taskbar discovery unavailable; native taskbar remains unchanged: {error}"
                    )),
                }
            }
        }

        // Keep the read-only inventory alive only for this verified Explorer host.
        // The state store retains only opaque IDs; no filesystem path is persisted.
        let mut desktop_inventory = match enumerate_desktop_items() {
            Ok(items) => {
                let user_count = items
                    .iter()
                    .filter(|item| item.source_folder() == DesktopFolder::User)
                    .count();
                let public_count = items
                    .iter()
                    .filter(|item| item.source_folder() == DesktopFolder::Public)
                    .count();
                let application_count = items
                    .iter()
                    .filter(|item| item.item().kind() == DesktopItemKind::Application)
                    .count();
                let folder_count = items
                    .iter()
                    .filter(|item| item.item().kind() == DesktopItemKind::Folder)
                    .count();
                let file_count = items
                    .iter()
                    .filter(|item| item.item().kind() == DesktopItemKind::File)
                    .count();
                report_status(&format!(
                    "WLDE filesystem Desktop snapshot ready: {} entries (user={} public={} apps={} folders={} files={})",
                    items.len(),
                    user_count,
                    public_count,
                    application_count,
                    folder_count,
                    file_count
                ));
                items
            }
            Err(error) => {
                report_status(&format!(
                    "WLDE filesystem Desktop snapshot unavailable; native desktop remains unchanged: {error}"
                ));
                Vec::new()
            }
        };

        let mut _restored_desktop_state = desktop_state_store
            .as_ref()
            .and_then(|store| load_committed_desktop_state(store, &desktop_inventory));
        if let Some(pipeline) = desktop_icon_pipeline.as_mut() {
            pipeline.begin_host_session();
            let queued = pipeline.request_missing(&desktop_inventory);
            if queued != 0 {
                report_status(&format!(
                    "WLDE queued {queued} Shell icons for background rasterization"
                ));
            }
        }

        let mut inventory_watcher = match watch_desktop_folders() {
            Ok(watcher) => Some(watcher),
            Err(error) => {
                report_status(&format!(
                    "Desktop change notifications unavailable; using bounded periodic inventory refresh: {error}"
                ));
                None
            }
        };
        let mut last_fallback_inventory_refresh = Instant::now();
        let mut last_namespace_refresh = Instant::now();
        let mut last_view_probe_refresh = Instant::now();

        loop {
            poll_native_window_events(
                &mut event_pump,
                native_event_wake_signal.as_ref(),
                windows_target.as_ref(),
                &event_clock,
                &mut traton_events,
                &mut event_router,
                &diagnostic_receiver,
                &mut native_window_event_batches,
                &mut native_event_full_mailboxes,
                &mut native_event_disconnected_subscribers,
                &mut last_native_event_report,
            );
            if let Some(pipeline) = desktop_icon_pipeline.as_mut() {
                let stats = pipeline.poll();
                if stats.completed != 0 || stats.failed != 0 || stats.stale_discarded != 0 {
                    report_status(&format!(
                        "WLDE Shell icons: cached={} failed={} stale-discarded={} cache-bytes={}",
                        stats.completed,
                        stats.failed,
                        stats.stale_discarded,
                        pipeline.cached_bytes()
                    ));
                }
                let queued = pipeline.request_missing(&desktop_inventory);
                if queued != 0 {
                    report_status(&format!(
                        "WLDE queued {queued} additional Shell icons for background rasterization"
                    ));
                }
            }

            if let Some(worker) = desktop_namespace_worker.as_mut() {
                while let Some(update) = worker.poll() {
                    match update {
                        DesktopNamespaceWorkerPoll::Ready {
                            generation,
                            snapshot,
                        } if generation == current_host_generation => {
                            let filesystem_items = snapshot
                                .items()
                                .iter()
                                .filter(|item| item.is_filesystem_backed())
                                .count();
                            let virtual_folders = snapshot
                                .items()
                                .iter()
                                .filter(|item| {
                                    item.kind() == DesktopNamespaceItemKind::VirtualFolder
                                })
                                .count();
                            let virtual_items = snapshot
                                .items()
                                .iter()
                                .filter(|item| item.kind() == DesktopNamespaceItemKind::VirtualItem)
                                .count();
                            report_status(&format!(
                                "WLDE Shell namespace snapshot ready: {} entries (filesystem={} virtual-folders={} virtual-items={} skipped={}); PIDL identities are session-only",
                                snapshot.len(),
                                filesystem_items,
                                virtual_folders,
                                virtual_items,
                                snapshot.skipped_items()
                            ));
                        }
                        DesktopNamespaceWorkerPoll::Ready { .. } => {
                            report_status(
                                "WLDE discarded a stale Shell namespace snapshot after Explorer host replacement"
                            );
                            if worker.request_refresh(current_host_generation) {
                                last_namespace_refresh = Instant::now();
                            }
                        }
                        DesktopNamespaceWorkerPoll::Failed {
                            generation,
                            message,
                        } if generation == current_host_generation => {
                            report_status(&format!(
                                "WLDE Shell namespace snapshot failed; native desktop presentation remains unchanged: {message}"
                            ));
                        }
                        DesktopNamespaceWorkerPoll::Failed { .. } => {
                            report_status(
                                "WLDE discarded an error from a previous Explorer host session",
                            );
                            if worker.request_refresh(current_host_generation) {
                                last_namespace_refresh = Instant::now();
                            }
                        }
                        DesktopNamespaceWorkerPoll::TimedOut { generation }
                            if generation == current_host_generation =>
                        {
                            report_status(
                                "WLDE Shell namespace enumeration exceeded 20 seconds; BGW remains responsive and will not spawn a replacement worker"
                            );
                        }
                        DesktopNamespaceWorkerPoll::TimedOut { .. } => {
                            report_status(
                                "WLDE previous Shell namespace request timed out after Explorer host replacement"
                            );
                        }
                    }
                }

                if last_namespace_refresh.elapsed() >= DESKTOP_NAMESPACE_REFRESH_INTERVAL
                    && worker.request_refresh(current_host_generation)
                {
                    last_namespace_refresh = Instant::now();
                }
            }

            if let Some(worker) = desktop_view_worker.as_mut() {
                while let Some(update) = worker.poll() {
                    match update {
                        DesktopViewWorkerPoll::Ready {
                            generation,
                            view_generation,
                            view_changed,
                            snapshot,
                        } if generation == current_host_generation => {
                            report_desktop_view_snapshot(Ok((
                                view_generation,
                                view_changed,
                                snapshot,
                            )));
                        }
                        DesktopViewWorkerPoll::Ready { .. } => {
                            report_status(
                                "WLDE discarded a stale Desktop view probe after Explorer host replacement"
                            );
                            let _ = worker.request_probe(current_host_generation, identity.clone());
                        }
                        DesktopViewWorkerPoll::Failed {
                            generation,
                            message,
                        } if generation == current_host_generation => {
                            report_desktop_view_snapshot(Err(message));
                        }
                        DesktopViewWorkerPoll::Failed { .. } => {
                            report_status(
                                "WLDE discarded a Desktop view probe error from a previous Explorer host session"
                            );
                            let _ = worker.request_probe(current_host_generation, identity.clone());
                        }
                        DesktopViewWorkerPoll::TimedOut { generation }
                            if generation == current_host_generation =>
                        {
                            report_status(
                                "WLDE live Desktop view probe exceeded 20 seconds; BGW and the independent namespace worker remain responsive"
                            );
                        }
                        DesktopViewWorkerPoll::TimedOut { .. } => {
                            report_status(
                                "WLDE previous Explorer Desktop view probe timed out; the worker remains single-flight and will not be replaced"
                            );
                        }
                    }
                }

                if last_view_probe_refresh.elapsed() >= DESKTOP_NAMESPACE_REFRESH_INTERVAL
                    && worker.request_probe(current_host_generation, identity.clone())
                {
                    last_view_probe_refresh = Instant::now();
                }
            }

            let icon_work_pending = desktop_icon_pipeline
                .as_ref()
                .is_some_and(DesktopIconPipeline::has_pending_work);
            let view_work_pending = desktop_view_worker
                .as_ref()
                .is_some_and(DesktopViewWorker::has_pending_work);
            let wait_interval = if icon_work_pending || view_work_pending {
                DESKTOP_ICON_POLL_INTERVAL
            } else {
                DESKTOP_HOST_RECHECK_INTERVAL
            };
            let watcher_result =
                inventory_watcher
                    .as_ref()
                    .map(|watcher| match native_event_wake_signal.as_ref() {
                        Some(signal) => watcher.wait_for_change_or_wake(wait_interval, signal),
                        None => watcher.wait_for_change(wait_interval).map(|changed| {
                            if changed {
                                DesktopInventoryWaitResult::DirectoryChanged
                            } else {
                                DesktopInventoryWaitResult::TimedOut
                            }
                        }),
                    });
            let inventory_changed = match watcher_result {
                Some(Ok(DesktopInventoryWaitResult::DirectoryChanged)) => true,
                Some(Ok(
                    DesktopInventoryWaitResult::NativeEvent | DesktopInventoryWaitResult::TimedOut,
                )) => false,
                Some(Err(error)) => {
                    report_status(&format!(
                        "Desktop change notification failed; falling back to periodic inventory refresh: {error}"
                    ));
                    inventory_watcher = None;
                    false
                }
                None => {
                    let native_event_woken = match native_event_wake_signal.as_ref() {
                        Some(signal) => match signal.wait_timeout(wait_interval) {
                            Ok(woken) => woken,
                            Err(error) => {
                                report_status(&format!(
                                    "BGW native-event wake wait failed; falling back to sleep: {error}"
                                ));
                                thread::sleep(wait_interval);
                                false
                            }
                        },
                        None => {
                            thread::sleep(wait_interval);
                            false
                        }
                    };
                    if !native_event_woken
                        && last_fallback_inventory_refresh.elapsed()
                            >= DESKTOP_HOST_RECHECK_INTERVAL
                    {
                        last_fallback_inventory_refresh = Instant::now();
                        true
                    } else {
                        false
                    }
                }
            };

            poll_native_window_events(
                &mut event_pump,
                native_event_wake_signal.as_ref(),
                windows_target.as_ref(),
                &event_clock,
                &mut traton_events,
                &mut event_router,
                &diagnostic_receiver,
                &mut native_window_event_batches,
                &mut native_event_full_mailboxes,
                &mut native_event_disconnected_subscribers,
                &mut last_native_event_report,
            );

            match monitor.wait_for_exit(Duration::ZERO) {
                Ok(true) => {
                    report_status(&format!(
                        "Explorer desktop process {} exited; rediscovering the Shell host",
                        identity.process_id()
                    ));
                    break;
                }
                Ok(false) => match is_same_desktop_host(&identity) {
                    Ok(true) => {}
                    Ok(false) => {
                        report_status(
                            "Explorer desktop host identity changed; rediscovering the Shell host",
                        );
                        break;
                    }
                    Err(error) => {
                        report_status(&format!(
                            "Explorer desktop host is no longer verifiable: {error}"
                        ));
                        break;
                    }
                },
                Err(error) => {
                    report_status(&format!(
                        "Explorer process wait failed; rediscovering the Shell host: {error}"
                    ));
                    break;
                }
            }
            if inventory_changed {
                match enumerate_desktop_items() {
                    Ok(refreshed) => {
                        let user_count = refreshed
                            .iter()
                            .filter(|item| item.source_folder() == DesktopFolder::User)
                            .count();
                        let public_count = refreshed
                            .iter()
                            .filter(|item| item.source_folder() == DesktopFolder::Public)
                            .count();
                        let application_count = refreshed
                            .iter()
                            .filter(|item| item.item().kind() == DesktopItemKind::Application)
                            .count();
                        let folder_count = refreshed
                            .iter()
                            .filter(|item| item.item().kind() == DesktopItemKind::Folder)
                            .count();
                        let file_count = refreshed
                            .iter()
                            .filter(|item| item.item().kind() == DesktopItemKind::File)
                            .count();
                        report_status(&format!(
                            "Desktop inventory refreshed: {} entries (user={} public={} apps={} folders={} files={})",
                            refreshed.len(),
                            user_count,
                            public_count,
                            application_count,
                            folder_count,
                            file_count
                        ));
                        desktop_inventory = refreshed;
                        _restored_desktop_state = desktop_state_store.as_ref().and_then(|store| {
                            load_committed_desktop_state(store, &desktop_inventory)
                        });
                        if let Some(worker) = desktop_namespace_worker.as_mut() {
                            if worker.request_refresh(current_host_generation) {
                                last_namespace_refresh = Instant::now();
                            }
                        }
                        if let Some(worker) = desktop_view_worker.as_mut() {
                            if worker.request_probe(current_host_generation, identity.clone()) {
                                last_view_probe_refresh = Instant::now();
                            }
                        }
                        if let Some(pipeline) = desktop_icon_pipeline.as_mut() {
                            pipeline.invalidate_path_fallbacks();
                            let queued = pipeline.request_missing(&desktop_inventory);
                            if queued != 0 {
                                report_status(&format!(
                                    "WLDE queued {queued} Shell icons after Desktop inventory refresh"
                                ));
                            }
                        }
                    }
                    Err(error) => report_status(&format!(
                        "Desktop inventory refresh failed; keeping last known snapshot: {error}"
                    )),
                }
            }
        }
        // Dropping the inventory releases its ephemeral path map; dropping the
        // monitor closes the process handle before the next host probe.
        drop(desktop_inventory);
    }
}

#[cfg(windows)]
fn report_desktop_view_snapshot(result: Result<(u64, bool, DesktopViewSnapshot), String>) {
    match result {
        Ok((view_generation, view_changed, snapshot)) => {
            let probe = snapshot.probe();
            let view_mode = snapshot
                .view_mode()
                .map(|mode| mode.to_string())
                .unwrap_or_else(|| "unknown".to_owned());
            let positioned = snapshot
                .items()
                .iter()
                .filter(|item| item.position.is_some())
                .count();
            report_status(&format!(
                "WLDE Explorer Desktop IFolderView snapshot ready (view_gen={} changed={}): owner pid={} locator={} view_mode={} items={} positioned={}",
                view_generation,
                view_changed,
                probe.owner_process_id(),
                probe.location().as_str(),
                view_mode,
                snapshot.items().len(),
                positioned
            ));
        }
        Err(error) => report_status(&format!(
            "WLDE Explorer Desktop IFolderView unavailable; native presentation remains unchanged: {error}"
        )),
    }
}

#[cfg(windows)]
fn load_committed_desktop_state(
    store: &DesktopStateStore,
    inventory: &[DesktopInventoryItem],
) -> Option<DesktopStateSnapshot> {
    match load_desktop_state(store, inventory) {
        Ok(Some(snapshot)) => {
            report_status(&format!(
                "WLDE local state validated: {} Groups and {} desktop placements; Group presentation remains disabled until crash-safe Shell restoration is available",
                snapshot.groups().len(),
                snapshot.layout().len()
            ));
            Some(snapshot)
        }
        Ok(None) => {
            report_status("No committed local WLDE Group/layout state exists yet");
            None
        }
        Err(error) => {
            report_status(&format!(
                "WLDE local state was not applied; the saved file was preserved and native desktop presentation remains unchanged: {error}"
            ));
            None
        }
    }
}

#[cfg(windows)]
fn report_status(message: &str) {
    report_debug_output(&format!("WinLook BGW: {message}"));
}

/// Reports a fatal BGW startup/runtime error through the platform debug channel.
pub fn report_fatal(message: &str) {
    report_debug_output(&format!("WinLook BGW fatal: {message}"));
}

#[cfg(windows)]
fn report_debug_output(message: &str) {
    use std::iter;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    extern "system" {
        fn OutputDebugStringW(output: *const u16);
    }

    let wide = std::ffi::OsStr::new(message)
        .encode_wide()
        .chain(iter::once(0))
        .collect::<Vec<_>>();
    unsafe {
        OutputDebugStringW(wide.as_ptr());
    }
}

#[cfg(not(windows))]
fn report_debug_output(message: &str) {
    eprintln!("{message}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use wl_wlde_win32::DesktopHostError;

    #[cfg(not(windows))]
    #[test]
    fn runtime_is_explicitly_unsupported_off_windows() {
        assert_eq!(run(), Err(BgwRuntimeError::UnsupportedPlatform));
    }

    #[test]
    fn host_discovery_errors_remain_typed() {
        let error = DesktopHostError::UnsupportedPlatform;
        assert_eq!(
            error.to_string(),
            "desktop-host discovery is available only on Windows"
        );
    }
}
