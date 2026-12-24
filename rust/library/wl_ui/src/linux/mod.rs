//! Linux native desktop backend (`wl_ui::linux`).
//!
//! Import with `use wl_ui::linux;`. Dynamically loads GTK 4, GTK 3, or X11
//! at runtime with zero compile-time `-dev` dependencies.

use crate::manager_app;

pub use crate::{UiApplication, UiBackend, UiBackendCapabilities, UiError, UiPage, UiWindowConfig};
pub use wl_ui_linux::{
    browse_file, browse_file_from, detect_native_toolkits, open_url, run_with_toolkit,
    LinuxBackend, LinuxToolkit, LinuxToolkitReport,
};

/// Human-readable backend identity.
pub const BACKEND: &str = "Native Linux (GTK 4 / GTK 3 / X11 dynamic)";

/// Starts the standard WinLook Manager model using the best available native Linux toolkit.
pub fn run() -> Result<(), UiError> {
    run_with(manager_app())
}

/// Starts an application model using the best available native Linux toolkit.
pub fn run_with(application: UiApplication) -> Result<(), UiError> {
    wl_ui_linux::run_with(application)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_the_linux_backend_contract() {
        assert_eq!(BACKEND, "Native Linux (GTK 4 / GTK 3 / X11 dynamic)");
        assert!(manager_app().validate().is_ok());
    }
}
