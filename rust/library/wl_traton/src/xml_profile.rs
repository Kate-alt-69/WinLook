//! Bounded declarative XML translation profile parser and validator.
//!
//! Traton XML profiles contain ONLY declarative target/namespace operations
//! (`<traton-profile>` -> `<operation .../>`). Executable scripts, DTDs, entity
//! expansion, and generic shell command elements are strictly rejected, and
//! every operation is compiled through [`ObjectRegistry::validate`].

use std::fmt;

use crate::{
    CapabilitySet, NamespacePath, NamespacePathError, ObjectRegistry, OperationAction,
    PropertyValue, QuirkRegistry, RegistryError, ValidatedOperation, WindowsTarget,
};

pub const MAX_XML_PROFILE_BYTES: usize = 32 * 1024;
pub const MAX_XML_OPERATIONS: usize = 128;

/// Error produced while parsing or compiling a declarative XML Traton profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XmlProfileError {
    EmptyInput,
    InputTooLarge,
    ForbiddenConstruct(&'static str),
    MalformedXml(String),
    UnsupportedVersion(String),
    MissingAttribute(&'static str),
    UnknownAttribute(String),
    InvalidAction(String),
    InvalidValue(String),
    TooManyOperations,
    InvalidNamespace(NamespacePathError),
    BlockedByQuirk(String),
    RegistryValidation(RegistryError),
}

impl fmt::Display for XmlProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => f.write_str("XML translation profile is empty"),
            Self::InputTooLarge => f.write_str("XML translation profile exceeds 32 KiB limit"),
            Self::ForbiddenConstruct(tag) => {
                write!(f, "forbidden non-declarative XML construct: {tag}")
            }
            Self::MalformedXml(msg) => write!(f, "malformed XML profile: {msg}"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported XML profile version: {v}"),
            Self::MissingAttribute(attr) => write!(f, "missing required XML attribute: {attr}"),
            Self::UnknownAttribute(attr) => write!(f, "unknown XML attribute: {attr}"),
            Self::InvalidAction(act) => write!(f, "invalid Traton operation action: {act}"),
            Self::InvalidValue(val) => write!(f, "invalid typed property value: {val}"),
            Self::TooManyOperations => f.write_str("XML profile exceeds maximum operation count"),
            Self::InvalidNamespace(err) => write!(f, "invalid namespace path: {err}"),
            Self::BlockedByQuirk(id) => write!(f, "operation blocked by active quirk: {id}"),
            Self::RegistryValidation(err) => write!(f, "registry validation failed: {err}"),
        }
    }
}

impl std::error::Error for XmlProfileError {}

/// Parsed but unvalidated operation entry inside `<traton-profile>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XmlProfileEntry {
    pub path: String,
    pub action: OperationAction,
    pub value: Option<PropertyValue>,
    pub allow_experimental: bool,
}

/// Validated, release-normalized operations produced by compiling an XML profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompiledXmlProfile {
    pub name: Option<String>,
    pub operations: Vec<ValidatedOperation>,
}

/// Parses a bounded declarative `<traton-profile>` document into entries without
/// validating against an OS target or registry yet.
pub fn parse_xml_profile(
    xml: &str,
) -> Result<(Option<String>, Vec<XmlProfileEntry>), XmlProfileError> {
    if xml.trim().is_empty() {
        return Err(XmlProfileError::EmptyInput);
    }
    if xml.len() > MAX_XML_PROFILE_BYTES {
        return Err(XmlProfileError::InputTooLarge);
    }

    let cleaned = strip_xml_comments(xml)?;
    let lower = cleaned.to_ascii_lowercase();
    for forbidden in [
        "<!doctype",
        "<!entity",
        "<?xml-stylesheet",
        "<script",
        "<cmd",
        "<exec",
        "<shell",
    ] {
        if lower.contains(forbidden) {
            return Err(XmlProfileError::ForbiddenConstruct(forbidden));
        }
    }

    let mut pos = skip_ws(&cleaned, 0);
    // Permit an optional standard `<?xml ... ?>` declaration only.
    if cleaned[pos..].starts_with("<?xml") {
        let close = cleaned[pos..]
            .find("?>")
            .ok_or_else(|| XmlProfileError::MalformedXml("unclosed XML declaration".to_owned()))?;
        pos = skip_ws(&cleaned, pos + close + 2);
    }

    let (root_name, root_attrs, root_self_closing, next_pos) = parse_tag(&cleaned, pos)?;
    if root_name != "traton-profile" {
        return Err(XmlProfileError::MalformedXml(format!(
            "expected <traton-profile> root element, got <{root_name}>"
        )));
    }

    let mut version: Option<String> = None;
    let mut profile_name: Option<String> = None;
    for (k, v) in root_attrs {
        match k.as_str() {
            "version" => version = Some(v),
            "name" => profile_name = Some(v),
            _ => return Err(XmlProfileError::UnknownAttribute(k)),
        }
    }
    match version.as_deref() {
        Some("1") => {}
        Some(other) => return Err(XmlProfileError::UnsupportedVersion(other.to_owned())),
        None => return Err(XmlProfileError::MissingAttribute("version")),
    }

    let mut entries = Vec::new();
    if root_self_closing {
        let tail = skip_ws(&cleaned, next_pos);
        if tail != cleaned.len() {
            return Err(XmlProfileError::MalformedXml(
                "unexpected trailing content after </traton-profile>".to_owned(),
            ));
        }
        return Ok((profile_name, entries));
    }

    pos = skip_ws(&cleaned, next_pos);
    loop {
        if pos >= cleaned.len() {
            return Err(XmlProfileError::MalformedXml(
                "missing </traton-profile> closing tag".to_owned(),
            ));
        }
        if cleaned[pos..].starts_with("</") {
            let end = cleaned[pos..]
                .find('>')
                .ok_or_else(|| XmlProfileError::MalformedXml("unclosed closing tag".to_owned()))?;
            let close_name = cleaned[pos + 2..pos + end].trim();
            if close_name != "traton-profile" {
                return Err(XmlProfileError::MalformedXml(format!(
                    "expected </traton-profile>, got </{close_name}>"
                )));
            }
            pos = skip_ws(&cleaned, pos + end + 1);
            if pos != cleaned.len() {
                return Err(XmlProfileError::MalformedXml(
                    "unexpected trailing content after </traton-profile>".to_owned(),
                ));
            }
            break;
        }

        let (tag_name, attrs, self_closing, after_tag) = parse_tag(&cleaned, pos)?;
        if tag_name != "operation" {
            return Err(XmlProfileError::ForbiddenConstruct("unexpected element"));
        }
        if !self_closing {
            // Support immediate `</operation>` with whitespace only.
            let close_pos = skip_ws(&cleaned, after_tag);
            if !cleaned[close_pos..].starts_with("</operation>") {
                return Err(XmlProfileError::MalformedXml(
                    "<operation> must be self-closing or empty".to_owned(),
                ));
            }
            pos = skip_ws(&cleaned, close_pos + "</operation>".len());
        } else {
            pos = skip_ws(&cleaned, after_tag);
        }

        if entries.len() >= MAX_XML_OPERATIONS {
            return Err(XmlProfileError::TooManyOperations);
        }

        let mut path: Option<String> = None;
        let mut action: Option<OperationAction> = None;
        let mut value_attr: Option<String> = None;
        let mut allow_experimental = false;

        for (k, v) in attrs {
            match k.as_str() {
                "path" => path = Some(v),
                "action" => {
                    action = Some(match v.as_str() {
                        "read" => OperationAction::Read,
                        "write" => OperationAction::Write,
                        "invoke" => OperationAction::Invoke,
                        "subscribe" => OperationAction::Subscribe,
                        _ => return Err(XmlProfileError::InvalidAction(v)),
                    });
                }
                "value" => value_attr = Some(v),
                "allow-experimental" => {
                    allow_experimental = match v.as_str() {
                        "true" => true,
                        "false" => false,
                        _ => return Err(XmlProfileError::InvalidValue(v)),
                    };
                }
                _ => return Err(XmlProfileError::UnknownAttribute(k)),
            }
        }

        let path = path.ok_or(XmlProfileError::MissingAttribute("path"))?;
        let action = action.ok_or(XmlProfileError::MissingAttribute("action"))?;
        let value = match value_attr {
            Some(raw) => Some(parse_property_value(&raw)?),
            None => None,
        };

        entries.push(XmlProfileEntry {
            path,
            action,
            value,
            allow_experimental,
        });
    }

    Ok((profile_name, entries))
}

/// Parses and validates an XML translation profile against the active
/// [`WindowsTarget`], [`CapabilitySet`], [`ObjectRegistry`], and [`QuirkRegistry`].
pub fn compile_xml_profile(
    xml: &str,
    target: &WindowsTarget,
    capabilities: &CapabilitySet,
    registry: &ObjectRegistry,
    quirks: &QuirkRegistry,
) -> Result<CompiledXmlProfile, XmlProfileError> {
    let (name, entries) = parse_xml_profile(xml)?;
    let mut operations = Vec::with_capacity(entries.len());

    for entry in entries {
        let parsed =
            NamespacePath::parse(&entry.path).map_err(XmlProfileError::InvalidNamespace)?;
        let resolved = parsed
            .resolve_release_alias(target)
            .map_err(XmlProfileError::InvalidNamespace)?;

        if let Some(blocked) = quirks
            .matching_target(target, &resolved)
            .into_iter()
            .find(|q| q.severity == crate::QuirkSeverity::Blocked)
        {
            return Err(XmlProfileError::BlockedByQuirk(blocked.id.clone()));
        }

        let validated = registry
            .validate(
                &resolved,
                entry.action,
                entry.value,
                target,
                capabilities,
                entry.allow_experimental,
            )
            .map_err(XmlProfileError::RegistryValidation)?;
        operations.push(validated);
    }

    Ok(CompiledXmlProfile { name, operations })
}

fn parse_property_value(raw: &str) -> Result<PropertyValue, XmlProfileError> {
    if raw == "true" {
        return Ok(PropertyValue::Boolean(true));
    }
    if raw == "false" {
        return Ok(PropertyValue::Boolean(false));
    }
    if let Some(variant) = raw.strip_prefix("enum:") {
        if variant.is_empty() {
            return Err(XmlProfileError::InvalidValue(raw.to_owned()));
        }
        return Ok(PropertyValue::Enumeration(variant.to_owned()));
    }
    if let Some(text) = raw.strip_prefix("text:") {
        if text.is_empty() {
            return Err(XmlProfileError::InvalidValue(raw.to_owned()));
        }
        return Ok(PropertyValue::Text(text.to_owned()));
    }
    if let Ok(i) = raw.parse::<i64>() {
        return Ok(PropertyValue::Integer(i));
    }
    Ok(PropertyValue::Text(raw.to_owned()))
}

fn strip_xml_comments(input: &str) -> Result<String, XmlProfileError> {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        let after_open = &rest[start + 4..];
        let end = after_open
            .find("-->")
            .ok_or_else(|| XmlProfileError::MalformedXml("unclosed XML comment".to_owned()))?;
        rest = &after_open[end + 3..];
    }
    out.push_str(rest);
    Ok(out)
}

fn skip_ws(input: &str, mut idx: usize) -> usize {
    let bytes = input.as_bytes();
    while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
        idx += 1;
    }
    idx
}

fn parse_tag(
    input: &str,
    start: usize,
) -> Result<(String, Vec<(String, String)>, bool, usize), XmlProfileError> {
    if !input[start..].starts_with('<') || input[start..].starts_with("</") {
        return Err(XmlProfileError::MalformedXml(
            "expected opening XML tag".to_owned(),
        ));
    }
    let bytes = input.as_bytes();
    let mut i = start + 1;
    let name_start = i;
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' && bytes[i] != b'/'
    {
        i += 1;
    }
    if i == name_start {
        return Err(XmlProfileError::MalformedXml(
            "empty XML tag name".to_owned(),
        ));
    }
    let tag_name = input[name_start..i].to_owned();
    let mut attrs = Vec::new();

    loop {
        i = skip_ws(input, i);
        if i >= bytes.len() {
            return Err(XmlProfileError::MalformedXml(
                "unexpected EOF in tag".to_owned(),
            ));
        }
        if bytes[i] == b'/' {
            if i + 1 >= bytes.len() || bytes[i + 1] != b'>' {
                return Err(XmlProfileError::MalformedXml("expected '/>'".to_owned()));
            }
            return Ok((tag_name, attrs, true, i + 2));
        }
        if bytes[i] == b'>' {
            return Ok((tag_name, attrs, false, i + 1));
        }

        let attr_start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' {
            i += 1;
        }
        if i == attr_start {
            return Err(XmlProfileError::MalformedXml(
                "empty attribute name".to_owned(),
            ));
        }
        let attr_name = input[attr_start..i].to_owned();
        i = skip_ws(input, i);
        if i >= bytes.len() || bytes[i] != b'=' {
            return Err(XmlProfileError::MalformedXml(
                "expected '=' after attribute".to_owned(),
            ));
        }
        i = skip_ws(input, i + 1);
        if i >= bytes.len() || (bytes[i] != b'"' && bytes[i] != b'\'') {
            return Err(XmlProfileError::MalformedXml(
                "expected quoted attribute value".to_owned(),
            ));
        }
        let quote = bytes[i];
        i += 1;
        let val_start = i;
        while i < bytes.len() && bytes[i] != quote {
            i += 1;
        }
        if i >= bytes.len() {
            return Err(XmlProfileError::MalformedXml(
                "unclosed attribute quote".to_owned(),
            ));
        }
        let raw_val = &input[val_start..i];
        let val = decode_entities(raw_val)?;
        attrs.push((attr_name, val));
        i += 1;
    }
}

fn decode_entities(raw: &str) -> Result<String, XmlProfileError> {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp..];
        let semi = after
            .find(';')
            .ok_or_else(|| XmlProfileError::MalformedXml("unterminated XML entity".to_owned()))?;
        let ent = &after[1..semi];
        match ent {
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "amp" => out.push('&'),
            "quot" => out.push('"'),
            "apos" => out.push('\''),
            _ => {
                return Err(XmlProfileError::MalformedXml(format!(
                    "unsupported XML entity &{ent};"
                )))
            }
        }
        rest = &after[semi + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Architecture, CapabilityRecord, CapabilityStatus, WindowsTargetInfo};

    fn win10_target() -> WindowsTarget {
        WindowsTarget::from_info(WindowsTargetInfo {
            product_name: Some("Windows 10 Pro".to_owned()),
            display_version: Some("22H2".to_owned()),
            edition: Some("Professional".to_owned()),
            installation_type: Some("Client".to_owned()),
            build_number: 19045,
            update_build_revision: Some(5000),
            process_architecture: Architecture::X64,
            system_architecture: Architecture::X64,
            process_id: 1,
            session_id: 1,
        })
        .unwrap()
    }

    #[test]
    fn compiles_declarative_profile_with_release_alias_against_registry() {
        let xml = r#"<?xml version="1.0"?>
        <!-- declarative WinLook taskbar layout preset -->
        <traton-profile version="1" name="compact">
            <operation action="write" path="windows.10.shell.taskbar.items.visibility(pinned-shortcut:item-1)" value="enum:hidden" allow-experimental="true" />
            <operation action="read" path="windows.10.shell.desktop.view.count" />
        </traton-profile>"#;

        let target = win10_target();
        let mut caps = CapabilitySet::new();
        caps.set(
            "shell.taskbar.item-visibility",
            CapabilityRecord {
                status: CapabilityStatus::Experimental,
                provider_id: Some("wl_wlde_win32.taskbar".to_owned()),
                reason: None,
            },
        )
        .unwrap();
        caps.set(
            "shell.desktop.view-count",
            CapabilityRecord {
                status: CapabilityStatus::Available,
                provider_id: Some("wl_wlde_win32.desktop-view".to_owned()),
                reason: None,
            },
        )
        .unwrap();

        let compiled = compile_xml_profile(
            xml,
            &target,
            &caps,
            &ObjectRegistry::standard(),
            &QuirkRegistry::standard(),
        )
        .unwrap();

        assert_eq!(compiled.name.as_deref(), Some("compact"));
        assert_eq!(compiled.operations.len(), 2);
        assert_eq!(
            compiled.operations[0].path.to_canonical_string(),
            "windows.10-22h2.shell.taskbar.items.visibility(pinned-shortcut:item-1)"
        );
        assert_eq!(
            compiled.operations[0].value,
            Some(PropertyValue::Enumeration("hidden".to_owned()))
        );
        assert_eq!(compiled.operations[1].action, OperationAction::Read);
    }

    #[test]
    fn rejects_non_declarative_scripts_and_entities() {
        let script_xml =
            r#"<traton-profile version="1"><script>alert(1)</script></traton-profile>"#;
        assert!(matches!(
            parse_xml_profile(script_xml),
            Err(XmlProfileError::ForbiddenConstruct("<script"))
        ));

        let dtd_xml = r#"<!DOCTYPE traton-profile><traton-profile version="1"/>"#;
        assert!(matches!(
            parse_xml_profile(dtd_xml),
            Err(XmlProfileError::ForbiddenConstruct("<!doctype"))
        ));
    }
}
