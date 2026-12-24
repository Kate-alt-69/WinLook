#![deny(unsafe_op_in_unsafe_fn)]

//! Fast, zero-compile-dependency native Linux backend for `wl_ui`.
//!
//! At runtime this crate probes and dynamically loads native system libraries
//! in priority order: GTK 4 (`libgtk-4.so.1`), GTK 3 (`libgtk-3.so.0`), and
//! X11 (`libX11.so.6`). On non-Linux targets it compiles cleanly and returns
//! explicit `UiError::Backend` errors.

use std::path::{Path, PathBuf};

pub use wl_ui_core::{
    UiApplication, UiBackend, UiBackendCapabilities, UiError, UiPage, UiWindowConfig,
};

#[cfg(target_os = "linux")]
mod css;
#[cfg(target_os = "linux")]
mod dynlib;
#[cfg(target_os = "linux")]
mod gtk;
#[cfg(target_os = "linux")]
mod x11;

/// Native Linux UI toolkit selection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LinuxToolkit {
    /// GTK 4 (`libgtk-4.so.1`) — preferred native Wayland/X11 toolkit with CSS support.
    Gtk4,
    /// GTK 3 (`libgtk-3.so.0`) — native fallback for older distributions.
    Gtk3,
    /// Raw X11 (`libX11.so.6`) — lightweight window fallback when GTK is absent.
    X11,
}

impl LinuxToolkit {
    /// Stable identifier for diagnostics.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gtk4 => "linux-gtk4",
            Self::Gtk3 => "linux-gtk3",
            Self::X11 => "linux-x11",
        }
    }

    /// Capabilities supported by this toolkit.
    pub fn capabilities(self) -> UiBackendCapabilities {
        match self {
            Self::Gtk4 | Self::Gtk3 => UiBackendCapabilities {
                native_window: true,
                css: true,
                animation: true,
                reduced_motion: true,
                accessibility: true,
            },
            Self::X11 => UiBackendCapabilities {
                native_window: true,
                css: false,
                animation: false,
                reduced_motion: false,
                accessibility: false,
            },
        }
    }
}

/// Summary of native Linux toolkits and desktop helpers available at runtime.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LinuxToolkitReport {
    pub has_wayland_display: bool,
    pub has_x11_display: bool,
    pub gtk4: bool,
    pub gtk3: bool,
    pub x11: bool,
    pub wayland_client: bool,
    pub xdg_open: bool,
    pub zenity: bool,
    pub kdialog: bool,
}

impl LinuxToolkitReport {
    /// Returns `true` if a graphical display session (`WAYLAND_DISPLAY` or `DISPLAY`) is set.
    pub fn has_display_session(&self) -> bool {
        self.has_wayland_display || self.has_x11_display
    }

    /// Returns all detected rendering toolkits in preference order.
    pub fn available_toolkits(&self) -> Vec<LinuxToolkit> {
        let mut list = Vec::new();
        if self.gtk4 {
            list.push(LinuxToolkit::Gtk4);
        }
        if self.gtk3 {
            list.push(LinuxToolkit::Gtk3);
        }
        if self.x11 {
            list.push(LinuxToolkit::X11);
        }
        list
    }

    /// Returns the fastest/richest toolkit available on the current system.
    pub fn recommended_toolkit(&self) -> Option<LinuxToolkit> {
        if self.gtk4 {
            Some(LinuxToolkit::Gtk4)
        } else if self.gtk3 {
            Some(LinuxToolkit::Gtk3)
        } else if self.x11 {
            Some(LinuxToolkit::X11)
        } else {
            None
        }
    }

    /// Returns actionable package-install guidance if no GTK runtime is installed.
    pub fn install_guidance(&self) -> Option<&'static str> {
        if self.gtk4 || self.gtk3 {
            None
        } else {
            Some(
				"Install GTK 4 for full native styling (Debian/Ubuntu: `sudo apt install libgtk-4-1`; Fedora: `sudo dnf install gtk4`; Arch: `sudo pacman -S gtk4`).",
			)
        }
    }
}

/// Probes the current Linux environment for native UI shared libraries and helpers.
pub fn detect_native_toolkits() -> LinuxToolkitReport {
    #[cfg(target_os = "linux")]
    {
        let has_wayland_display =
            std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
        let has_x11_display = std::env::var_os("DISPLAY").is_some_and(|v| !v.is_empty());
        LinuxToolkitReport {
            has_wayland_display,
            has_x11_display,
            gtk4: dynlib::DynamicLibrary::open_any(&["libgtk-4.so.1", "libgtk-4.so"]).is_ok(),
            gtk3: dynlib::DynamicLibrary::open_any(&["libgtk-3.so.0", "libgtk-3.so"]).is_ok(),
            x11: dynlib::DynamicLibrary::open_any(&["libX11.so.6", "libX11.so"]).is_ok(),
            wayland_client: dynlib::DynamicLibrary::open_any(&[
                "libwayland-client.so.0",
                "libwayland-client.so",
            ])
            .is_ok(),
            xdg_open: command_exists("xdg-open"),
            zenity: command_exists("zenity"),
            kdialog: command_exists("kdialog"),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        LinuxToolkitReport::default()
    }
}

#[cfg(target_os = "linux")]
fn command_exists(name: &str) -> bool {
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path_var).any(|dir| {
        let candidate = dir.join(name);
        candidate.is_file()
    })
}

/// Portable `UiBackend` implementation for Linux native toolkits.
#[derive(Clone, Debug, Default)]
pub struct LinuxBackend {
    preferred: Option<LinuxToolkit>,
}

impl LinuxBackend {
    /// Creates a backend that auto-selects the best available native toolkit.
    pub fn new() -> Self {
        Self { preferred: None }
    }

    /// Creates a backend pinned to a specific [`LinuxToolkit`].
    pub fn with_toolkit(toolkit: LinuxToolkit) -> Self {
        Self {
            preferred: Some(toolkit),
        }
    }

    /// Resolves which toolkit will be used on this system.
    pub fn resolved_toolkit(&self) -> Option<LinuxToolkit> {
        self.preferred
            .or_else(|| detect_native_toolkits().recommended_toolkit())
    }
}

impl UiBackend for LinuxBackend {
    fn name(&self) -> &'static str {
        self.resolved_toolkit()
            .map(LinuxToolkit::as_str)
            .unwrap_or("linux-unavailable")
    }

    fn capabilities(&self) -> UiBackendCapabilities {
        self.resolved_toolkit()
            .map(LinuxToolkit::capabilities)
            .unwrap_or_default()
    }

    fn run(&mut self, application: UiApplication) -> Result<(), UiError> {
        match self.preferred {
            Some(toolkit) => run_with_toolkit(application, toolkit),
            None => run_with(application),
        }
    }
}

/// Runs `application` using the best available native Linux toolkit.
pub fn run_with(application: UiApplication) -> Result<(), UiError> {
    application.validate()?;
    #[cfg(target_os = "linux")]
    {
        let report = detect_native_toolkits();
        if !report.has_display_session() {
            return Err(UiError::Backend(
                "no active Wayland or X11 display session (WAYLAND_DISPLAY and DISPLAY are unset)"
                    .to_string(),
            ));
        }
        match report.recommended_toolkit() {
            Some(toolkit) => run_with_toolkit(application, toolkit),
            None => Err(UiError::Backend(format!(
                "no native Linux GUI toolkit found (checked GTK 4, GTK 3, X11). {}",
                report.install_guidance().unwrap_or_default()
            ))),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = application;
        Err(UiError::Backend(
            "the wl_ui Linux backend can only run on Linux".to_string(),
        ))
    }
}

/// Runs `application` using a specific [`LinuxToolkit`].
pub fn run_with_toolkit(application: UiApplication, toolkit: LinuxToolkit) -> Result<(), UiError> {
    application.validate()?;
    #[cfg(target_os = "linux")]
    {
        match toolkit {
            LinuxToolkit::Gtk4 => gtk::run_gtk4(application),
            LinuxToolkit::Gtk3 => gtk::run_gtk3(application),
            LinuxToolkit::X11 => x11::run_x11(application),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (application, toolkit);
        Err(UiError::Backend(
            "the wl_ui Linux backend can only run on Linux".to_string(),
        ))
    }
}

/// Opens a native Linux file picker (`zenity` or `kdialog`) and returns the selected path.
pub fn browse_file(
    title: &str,
    filter_description: &str,
    filter_pattern: &str,
) -> Result<Option<PathBuf>, UiError> {
    browse_file_from(title, filter_description, filter_pattern, None)
}

/// Opens a native Linux file picker at an optional starting directory.
pub fn browse_file_from(
    title: &str,
    filter_description: &str,
    filter_pattern: &str,
    initial_directory: Option<&Path>,
) -> Result<Option<PathBuf>, UiError> {
    #[cfg(target_os = "linux")]
    {
        if command_exists("zenity") {
            let mut cmd = std::process::Command::new("zenity");
            cmd.arg("--file-selection").arg("--title").arg(title);
            if !filter_pattern.trim().is_empty() {
                cmd.arg("--file-filter")
                    .arg(format!("{filter_description} | {filter_pattern}"));
            }
            if let Some(dir) = initial_directory {
                cmd.current_dir(dir);
            }
            let output = cmd
                .output()
                .map_err(|e| UiError::Backend(format!("failed to launch zenity: {e}")))?;
            if output.status.success() {
                let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if raw.is_empty() {
                    return Ok(None);
                }
                return Ok(Some(PathBuf::from(raw)));
            }
            return Ok(None);
        }
        if command_exists("kdialog") {
            let start_dir = initial_directory
                .map(|p| p.as_os_str().to_os_string())
                .unwrap_or_else(|| std::ffi::OsString::from("."));
            let mut cmd = std::process::Command::new("kdialog");
            cmd.arg("--getopenfilename")
                .arg(start_dir)
                .arg(filter_pattern)
                .arg("--title")
                .arg(title);
            let output = cmd
                .output()
                .map_err(|e| UiError::Backend(format!("failed to launch kdialog: {e}")))?;
            if output.status.success() {
                let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if raw.is_empty() {
                    return Ok(None);
                }
                return Ok(Some(PathBuf::from(raw)));
            }
            return Ok(None);
        }
        Err(UiError::Backend(
            "no native Linux file picker helper found (install zenity or kdialog)".to_string(),
        ))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (title, filter_description, filter_pattern, initial_directory);
        Err(UiError::Backend(
            "the Linux file picker is only available on Linux".to_string(),
        ))
    }
}

/// Opens a validated HTTPS URL using `xdg-open`.
pub fn open_url(url: &str) -> Result<(), UiError> {
    if !url.starts_with("https://") || url.contains('\0') {
        return Err(UiError::Backend("only HTTPS links are allowed".to_string()));
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|e| UiError::Backend(format!("failed to launch xdg-open: {e}")))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = url;
        Err(UiError::Backend(
            "xdg-open is only available on Linux".to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wl_ui_core::{UiApplication, UiBranding, UiPage, UiTheme};

    #[test]
    fn toolkit_capabilities_distinguish_gtk_and_x11() {
        let gtk4 = LinuxToolkit::Gtk4.capabilities();
        assert!(gtk4.native_window && gtk4.css && gtk4.animation && gtk4.accessibility);

        let x11 = LinuxToolkit::X11.capabilities();
        assert!(x11.native_window);
        assert!(!x11.css);
    }

    #[test]
    fn open_url_rejects_non_https_and_nul_bytes() {
        assert!(open_url("http://example.com").is_err());
        assert!(open_url("file:///etc/passwd").is_err());
        assert!(open_url("https://example.com/\0bad").is_err());
    }

    #[test]
    fn toolkit_report_orders_gtk4_before_gtk3_and_x11() {
        let report = LinuxToolkitReport {
            gtk4: true,
            gtk3: true,
            x11: true,
            ..Default::default()
        };
        assert_eq!(report.recommended_toolkit(), Some(LinuxToolkit::Gtk4));
        assert_eq!(
            report.available_toolkits(),
            vec![LinuxToolkit::Gtk4, LinuxToolkit::Gtk3, LinuxToolkit::X11]
        );
        assert!(report.install_guidance().is_none());
    }

    #[test]
    fn toolkit_report_provides_install_guidance_when_gtk_missing() {
        let report = LinuxToolkitReport {
            x11: true,
            ..Default::default()
        };
        assert_eq!(report.recommended_toolkit(), Some(LinuxToolkit::X11));
        assert!(report.install_guidance().is_some());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn gtk_css_generation_includes_branding_and_theme_tokens() {
        let app = UiApplication::new("WinLook")
            .branding(UiBranding::new("WinLook").mark("WL").tagline("Desktop"))
            .theme(UiTheme::dark())
            .page(UiPage::new("home", "Home", "Overview"));
        let css = css::build_gtk_css(&app);
        assert!(css.contains("window.wl-window"));
        assert!(css.contains(".wl-brand-mark"));
        assert!(css.contains(".wl-page-title"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn detect_native_toolkits_runs_cleanly_on_host() {
        let report = detect_native_toolkits();
        // On this Ubuntu host libX11.so.6 is installed.
        assert!(report.x11);
    }
}
