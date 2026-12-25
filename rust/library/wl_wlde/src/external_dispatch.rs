//! Typed external-engine request dispatch, exit-code acknowledgement, and
//! bounded dispatch history for Lively, Rainmeter, and Wallpaper Engine.
//!
//! Commands are built exclusively from validated adapter objects using
//! argument-array `std::process::Command` builders—never shell strings.

use std::collections::VecDeque;
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

use crate::{
    LivelyCloseTarget, LivelyInstall, LivelySeekPosition, LivelyTarget, MonitorPresentationMap,
    MonitorTopology, PresentationMapError, RainmeterConfig, RainmeterIni, RainmeterInstall,
    RainmeterVisibility, WallpaperEngineInstall, WallpaperPresenter, WallpaperTarget,
};

pub const MAX_EXTERNAL_DISPATCH_HISTORY: usize = 64;
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Typed external-engine request suitable for Manager->BGW IPC dispatch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExternalEngineCommand {
    LivelySetWallpaper {
        install: LivelyInstall,
        target: LivelyTarget,
        monitor: Option<u32>,
    },
    LivelyCloseWallpaper {
        install: LivelyInstall,
        target: LivelyCloseTarget,
    },
    LivelySetPlayback {
        install: LivelyInstall,
        enabled: bool,
    },
    LivelySetVolume {
        install: LivelyInstall,
        volume: u8,
    },
    LivelySeek {
        install: LivelyInstall,
        monitor: Option<u32>,
        position: LivelySeekPosition,
    },
    LivelySetProperty {
        install: LivelyInstall,
        name: String,
        value: String,
        monitor: Option<u32>,
    },
    RainmeterActivate {
        install: RainmeterInstall,
        config: RainmeterConfig,
        ini: Option<RainmeterIni>,
    },
    RainmeterDeactivate {
        install: RainmeterInstall,
        config: RainmeterConfig,
    },
    RainmeterRefresh {
        install: RainmeterInstall,
        config: RainmeterConfig,
    },
    RainmeterRefreshAll {
        install: RainmeterInstall,
    },
    RainmeterSetVisibility {
        install: RainmeterInstall,
        config: RainmeterConfig,
        visibility: RainmeterVisibility,
    },
    RainmeterMove {
        install: RainmeterInstall,
        config: RainmeterConfig,
        x: i32,
        y: i32,
    },
    WallpaperEngineOpen {
        install: WallpaperEngineInstall,
        target: WallpaperTarget,
        monitor_index: Option<u32>,
    },
}

impl ExternalEngineCommand {
    /// Builds the argument-array `Command` for this typed request.
    pub fn build_command(&self) -> Result<Command, String> {
        match self {
            Self::LivelySetWallpaper {
                install,
                target,
                monitor,
            } => Ok(install.command_set_wallpaper(target, *monitor)),
            Self::LivelyCloseWallpaper { install, target } => {
                Ok(install.command_close_wallpaper(*target))
            }
            Self::LivelySetPlayback { install, enabled } => {
                Ok(install.command_set_playback(*enabled))
            }
            Self::LivelySetVolume { install, volume } => install
                .command_set_volume(*volume)
                .map_err(|error| error.to_string()),
            Self::LivelySeek {
                install,
                monitor,
                position,
            } => install
                .command_seek_wallpaper(*monitor, *position)
                .map_err(|error| error.to_string()),
            Self::LivelySetProperty {
                install,
                name,
                value,
                monitor,
            } => install
                .command_set_property_on_monitor(name, value, *monitor)
                .map_err(|error| error.to_string()),
            Self::RainmeterActivate {
                install,
                config,
                ini,
            } => Ok(install.command_activate_config(config, ini.as_ref())),
            Self::RainmeterDeactivate { install, config } => {
                Ok(install.command_deactivate_config(config))
            }
            Self::RainmeterRefresh { install, config } => {
                Ok(install.command_refresh_config(config))
            }
            Self::RainmeterRefreshAll { install } => Ok(install.command_refresh_all()),
            Self::RainmeterSetVisibility {
                install,
                config,
                visibility,
            } => Ok(install.command_set_visibility(config, *visibility)),
            Self::RainmeterMove {
                install,
                config,
                x,
                y,
            } => Ok(install.command_move_config(config, *x, *y)),
            Self::WallpaperEngineOpen {
                install,
                target,
                monitor_index,
            } => install
                .command_open_wallpaper(target, *monitor_index)
                .map_err(|error| error.to_string()),
        }
    }

    pub fn engine_name(&self) -> &'static str {
        match self {
            Self::LivelySetWallpaper { .. }
            | Self::LivelyCloseWallpaper { .. }
            | Self::LivelySetPlayback { .. }
            | Self::LivelySetVolume { .. }
            | Self::LivelySeek { .. }
            | Self::LivelySetProperty { .. } => "Lively",
            Self::RainmeterActivate { .. }
            | Self::RainmeterDeactivate { .. }
            | Self::RainmeterRefresh { .. }
            | Self::RainmeterRefreshAll { .. }
            | Self::RainmeterSetVisibility { .. }
            | Self::RainmeterMove { .. } => "Rainmeter",
            Self::WallpaperEngineOpen { .. } => "WallpaperEngine",
        }
    }
}

/// A typed dispatch request tagged with a caller-supplied request ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalEngineRequest {
    pub request_id: u64,
    pub command: ExternalEngineCommand,
}

/// Acknowledgement status observed after spawning an external engine command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExternalEngineOutcome {
    Acknowledged { exit_code: Option<i32> },
    NonZeroExit { exit_code: Option<i32> },
    TimedOut,
    ValidationFailed(String),
    LaunchFailed(String),
}

impl ExternalEngineOutcome {
    pub fn is_acknowledged(&self) -> bool {
        matches!(self, Self::Acknowledged { .. })
    }
}

/// Recorded outcome of one dispatched external-engine request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalDispatchRecord {
    pub request_id: u64,
    pub engine: &'static str,
    pub outcome: ExternalEngineOutcome,
}

/// Tracks active per-monitor presenter assignments alongside confirmed hand-off
/// status; a requested presenter only becomes `confirmed` after a successful
/// command acknowledgement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorPresentationCoordinator {
    desired: MonitorPresentationMap,
    confirmed: MonitorPresentationMap,
}

impl MonitorPresentationCoordinator {
    pub fn new(topology: &MonitorTopology) -> Self {
        let native = MonitorPresentationMap::native_for(topology);
        Self {
            desired: native.clone(),
            confirmed: native,
        }
    }

    pub fn desired(&self) -> &MonitorPresentationMap {
        &self.desired
    }

    pub fn confirmed(&self) -> &MonitorPresentationMap {
        &self.confirmed
    }

    /// Requests a presenter change on `monitor_id`. `confirmed` remains unchanged
    /// until `acknowledge_handoff` confirms the command succeeded.
    pub fn request_presenter(
        &mut self,
        topology: &MonitorTopology,
        monitor_id: &str,
        presenter: WallpaperPresenter,
    ) -> Result<(), PresentationMapError> {
        self.desired.set_presenter(topology, monitor_id, presenter)
    }

    /// Marks `monitor_id` as runtime-confirmed only if `outcome.is_acknowledged()`
    /// and `presenter` matches the desired assignment.
    pub fn acknowledge_handoff(
        &mut self,
        topology: &MonitorTopology,
        monitor_id: &str,
        presenter: WallpaperPresenter,
        outcome: &ExternalEngineOutcome,
    ) -> Result<bool, PresentationMapError> {
        if !outcome.is_acknowledged() {
            return Ok(false);
        }
        if self.desired.presenter_for(monitor_id) != Some(presenter) {
            return Ok(false);
        }
        self.confirmed
            .set_presenter(topology, monitor_id, presenter)?;
        Ok(true)
    }
}

/// Bounded external-engine command dispatcher with exit-code/timeout tracking.
#[derive(Debug, Default)]
pub struct ExternalCommandDispatcher {
    history: VecDeque<ExternalDispatchRecord>,
}

impl ExternalCommandDispatcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn history(&self) -> &VecDeque<ExternalDispatchRecord> {
        &self.history
    }

    /// Validates, spawns, and waits up to `timeout` for `request` to complete.
    pub fn dispatch_with_timeout(
        &mut self,
        request: ExternalEngineRequest,
        timeout: Duration,
    ) -> ExternalDispatchRecord {
        let engine = request.command.engine_name();
        let outcome = match request.command.build_command() {
            Err(reason) => ExternalEngineOutcome::ValidationFailed(reason),
            Ok(mut cmd) => match cmd.spawn() {
                Err(error) => ExternalEngineOutcome::LaunchFailed(error.to_string()),
                Ok(child) => wait_for_child_outcome(child, timeout),
            },
        };
        let record = ExternalDispatchRecord {
            request_id: request.request_id,
            engine,
            outcome,
        };
        if self.history.len() >= MAX_EXTERNAL_DISPATCH_HISTORY {
            self.history.pop_front();
        }
        self.history.push_back(record.clone());
        record
    }
}

fn wait_for_child_outcome(mut child: Child, timeout: Duration) -> ExternalEngineOutcome {
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let exit_code = status.code();
                return if status.success() {
                    ExternalEngineOutcome::Acknowledged { exit_code }
                } else {
                    ExternalEngineOutcome::NonZeroExit { exit_code }
                };
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return ExternalEngineOutcome::TimedOut;
                }
                thread::sleep(POLL_INTERVAL);
            }
            Err(error) => {
                return ExternalEngineOutcome::LaunchFailed(error.to_string());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Monitor, Rect};
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_ID: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(prefix: &str) -> std::path::PathBuf {
        let id = TEST_ID.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "winlook-dispatch-{prefix}-{}-{id}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn coordinator_only_confirms_presenter_after_acknowledged_outcome() {
        let bounds = Rect::new(0.0, 0.0, 1920.0, 1080.0).unwrap();
        let topology =
            MonitorTopology::new(vec![
                Monitor::new("\\\\.\\DISPLAY1", bounds, bounds, true).unwrap()
            ])
            .unwrap();
        let mut coordinator = MonitorPresentationCoordinator::new(&topology);
        coordinator
            .request_presenter(&topology, "\\\\.\\DISPLAY1", WallpaperPresenter::Lively)
            .unwrap();
        assert_eq!(
            coordinator.confirmed().presenter_for("\\\\.\\DISPLAY1"),
            Some(WallpaperPresenter::NativeWlde)
        );

        let failed = ExternalEngineOutcome::NonZeroExit { exit_code: Some(1) };
        assert!(!coordinator
            .acknowledge_handoff(
                &topology,
                "\\\\.\\DISPLAY1",
                WallpaperPresenter::Lively,
                &failed
            )
            .unwrap());
        assert_eq!(
            coordinator.confirmed().presenter_for("\\\\.\\DISPLAY1"),
            Some(WallpaperPresenter::NativeWlde)
        );

        let ok = ExternalEngineOutcome::Acknowledged { exit_code: Some(0) };
        assert!(coordinator
            .acknowledge_handoff(
                &topology,
                "\\\\.\\DISPLAY1",
                WallpaperPresenter::Lively,
                &ok
            )
            .unwrap());
        assert_eq!(
            coordinator.confirmed().presenter_for("\\\\.\\DISPLAY1"),
            Some(WallpaperPresenter::Lively)
        );
    }

    #[test]
    fn dispatcher_records_validation_failures_and_bounds_history() {
        let dir = temp_dir("bounds");
        let lively_exe = dir.join("livelycu.exe");
        fs::write(&lively_exe, b"stub").unwrap();
        let install = LivelyInstall::from_executable(&lively_exe).unwrap();

        let mut dispatcher = ExternalCommandDispatcher::new();
        for request_id in 0..(MAX_EXTERNAL_DISPATCH_HISTORY + 5) as u64 {
            let record = dispatcher.dispatch_with_timeout(
                ExternalEngineRequest {
                    request_id,
                    command: ExternalEngineCommand::LivelySetVolume {
                        install: install.clone(),
                        volume: 101,
                    },
                },
                Duration::from_millis(50),
            );
            assert!(matches!(
                record.outcome,
                ExternalEngineOutcome::ValidationFailed(_)
            ));
            assert_eq!(record.engine, "Lively");
        }
        assert_eq!(dispatcher.history().len(), MAX_EXTERNAL_DISPATCH_HISTORY);
        assert_eq!(dispatcher.history().front().unwrap().request_id, 5);
        let _ = fs::remove_dir_all(&dir);
    }
}
