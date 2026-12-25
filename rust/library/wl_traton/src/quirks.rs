//! Build- and UBR-scoped quirk registry for Traton namespace paths.
//!
//! Quirks let WinLook keep Windows-release differences explicit rather than
//! burying undocumented workarounds inside generic handlers.

use crate::{NamespacePath, WindowsFamily, WindowsTarget};

/// Impact severity of a build-specific or UBR-specific Windows quirk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QuirkSeverity {
    Info,
    Warning,
    WorkaroundRequired,
    Blocked,
}

/// One documented compatibility quirk matched by OS family, build, UBR, and path prefix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuirkRecord {
    pub id: String,
    pub family: Option<WindowsFamily>,
    pub min_build: u32,
    pub max_build: Option<u32>,
    pub min_ubr: Option<u32>,
    pub max_ubr: Option<u32>,
    pub affected_object_path: String,
    pub severity: QuirkSeverity,
    pub summary: String,
    pub workaround: Option<String>,
}

impl QuirkRecord {
    /// Returns true if this quirk applies to `target` and canonical `path`.
    pub fn matches(&self, target: &WindowsTarget, path: &NamespacePath) -> bool {
        if let Some(family) = self.family {
            if target.family() != family {
                return false;
            }
        }
        let build = target.build_number();
        if build < self.min_build {
            return false;
        }
        if let Some(max_build) = self.max_build {
            if build > max_build {
                return false;
            }
        }
        if let Some(min_ubr) = self.min_ubr {
            match target.update_build_revision() {
                Some(ubr) if ubr >= min_ubr => {}
                _ => return false,
            }
        }
        if let Some(max_ubr) = self.max_ubr {
            match target.update_build_revision() {
                Some(ubr) if ubr <= max_ubr => {}
                _ => return false,
            }
        }

        let object_key = format!("{}.{}", path.subsystem(), path.object());
        if self.affected_object_path == object_key {
            return true;
        }
        let full_member = if path.sub_properties().is_empty() {
            object_key
        } else {
            format!("{object_key}.{}", path.sub_properties().join("."))
        };
        full_member == self.affected_object_path
            || full_member.starts_with(&format!("{}.", self.affected_object_path))
    }
}

/// Collection of registered build/UBR quirks consulted by providers and planners.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuirkRegistry {
    records: Vec<QuirkRecord>,
}

impl QuirkRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Standard documented Windows 10/11 Shell quirk table.
    pub fn standard() -> Self {
        let mut registry = Self::new();
        registry.register(QuirkRecord {
            id: "win11-taskbar-legacy-anchor-readonly".to_owned(),
            family: Some(WindowsFamily::Windows11),
            min_build: 22000,
            max_build: None,
            min_ubr: None,
            max_ubr: None,
            affected_object_path: "shell.taskbar.surface.anchor".to_owned(),
            severity: QuirkSeverity::Warning,
            summary: "Windows 11 XAML taskbar fixes bottom alignment natively; edge re-anchoring requires explicit capability verification.".to_owned(),
            workaround: Some("Inspect shell.taskbar.surface.anchor capability before writing non-bottom anchors.".to_owned()),
        });
        registry.register(QuirkRecord {
            id: "win10-22h2-desktop-icon-host-generation".to_owned(),
            family: Some(WindowsFamily::Windows10),
            min_build: 19041,
            max_build: Some(19045),
            min_ubr: None,
            max_ubr: None,
            affected_object_path: "shell.desktop.host.generation".to_owned(),
            severity: QuirkSeverity::Info,
            summary: "Explorer shell restarts rotate WorkerW/Progman view HWNDs while preserving filesystem Desktop items.".to_owned(),
            workaround: Some("Invalidate cached STA view snapshots whenever host.generation increments.".to_owned()),
        });
        registry
    }

    pub fn register(&mut self, record: QuirkRecord) {
        self.records.push(record);
    }

    pub fn matching_target(
        &self,
        target: &WindowsTarget,
        path: &NamespacePath,
    ) -> Vec<&QuirkRecord> {
        self.records
            .iter()
            .filter(|record| record.matches(target, path))
            .collect()
    }

    pub fn is_blocked(&self, target: &WindowsTarget, path: &NamespacePath) -> bool {
        self.matching_target(target, path)
            .iter()
            .any(|record| record.severity == QuirkSeverity::Blocked)
    }

    pub fn records(&self) -> &[QuirkRecord] {
        &self.records
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Architecture, WindowsTargetInfo};

    fn make_target(family: WindowsFamily, build: u32, ubr: u32) -> WindowsTarget {
        let product = match family {
            WindowsFamily::Windows10 => "Windows 10 Pro",
            WindowsFamily::Windows11 => "Windows 11 Pro",
            WindowsFamily::WindowsServer => "Windows Server",
        };
        WindowsTarget::from_info(WindowsTargetInfo {
            product_name: Some(product.to_owned()),
            display_version: Some("22H2".to_owned()),
            edition: Some("Professional".to_owned()),
            installation_type: Some("Client".to_owned()),
            build_number: build,
            update_build_revision: Some(ubr),
            process_architecture: Architecture::X64,
            system_architecture: Architecture::X64,
            process_id: 1,
            session_id: 1,
        })
        .unwrap()
    }

    #[test]
    fn quirk_registry_matches_family_build_and_ubr_bounds() {
        let mut registry = QuirkRegistry::standard();
        registry.register(QuirkRecord {
            id: "blocked-old-ubr".to_owned(),
            family: Some(WindowsFamily::Windows11),
            min_build: 26100,
            max_build: Some(26100),
            min_ubr: Some(100),
            max_ubr: Some(500),
            affected_object_path: "shell.desktop".to_owned(),
            severity: QuirkSeverity::Blocked,
            summary: "blocked test range".to_owned(),
            workaround: None,
        });

        let win11_anchor =
            NamespacePath::parse("windows.11-24h2.shell.taskbar.surface.anchor").unwrap();
        let win11_target = make_target(WindowsFamily::Windows11, 26100, 250);
        let matches = registry.matching_target(&win11_target, &win11_anchor);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].id, "win11-taskbar-legacy-anchor-readonly");

        let desktop_path =
            NamespacePath::parse("windows.11-24h2.shell.desktop.view.count").unwrap();
        assert!(registry.is_blocked(&win11_target, &desktop_path));

        let patched_target = make_target(WindowsFamily::Windows11, 26100, 900);
        assert!(!registry.is_blocked(&patched_target, &desktop_path));
    }
}
