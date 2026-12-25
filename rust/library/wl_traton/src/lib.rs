//! Traton is WinLook's version-aware Windows object and provider layer.
//!
//! The portable core parses the namespace, detects/represents Windows targets,
//! validates typed object/member requests, tracks capability evidence, selects
//! compatible provider descriptors and transports bounded normalized events.
//! Win32 calls are isolated in the Windows platform adapter.

#![deny(unsafe_op_in_unsafe_fn)]

mod capability;
mod events;
mod namespace;
mod objects;
mod provider;
mod registry;
mod target;
mod taskbar;
mod win_event;

#[cfg(windows)]
mod windows;

mod quirks;
mod xml_profile;

pub use capability::{CapabilityError, CapabilityRecord, CapabilitySet, CapabilityStatus};
pub use events::{
    BoundedEventQueue, EventQueueError, EventQueuePushResult, TratonEvent, TratonEventKind,
    TratonEventPayload, DEFAULT_EVENT_QUEUE_CAPACITY, MAX_EVENT_QUEUE_CAPACITY,
};
pub use namespace::{NamespacePath, NamespacePathError};
pub use objects::{ObjectReference, ObjectReferenceError, ObjectReferenceKind};
pub use provider::{
    AppliedState, OperationResult, OperationStatus, ProviderCatalog, ProviderDescriptor,
    ProviderError, ProviderKind, RestoreSnapshot, TranslationProvider, MAX_RESTORE_PAYLOAD_BYTES,
};
pub use quirks::{QuirkRecord, QuirkRegistry, QuirkSeverity};
pub use registry::{
    ArgumentPolicy, MemberDefinition, ObjectDefinition, ObjectKind, ObjectOwnership,
    ObjectRegistry, OperationAction, PropertyValue, RegistryError, ValidatedOperation, ValueSchema,
};
pub use target::{
    Architecture, TargetDetectionError, WindowsFamily, WindowsTarget, WindowsTargetInfo,
};
pub use taskbar::{
    TaskbarDiscoveryError, TaskbarRect, TaskbarSnapshot, TaskbarWindow, TaskbarWindowRole,
    Win10_22H2TaskbarDiscoveryProvider, MAX_TASKBAR_WINDOWS, TASKBAR_WINDOW_COUNT_MEMBER,
    TASKBAR_WINDOW_DISCOVERY_CAPABILITY_ID, TASKBAR_WINDOW_DISCOVERY_PROVIDER_ID,
};
pub use win_event::{classify_win_event, WinEventCategory, WIN_EVENT_HOOK_RANGES};
pub use xml_profile::{
    compile_xml_profile, parse_xml_profile, CompiledXmlProfile, XmlProfileEntry, XmlProfileError,
    MAX_XML_OPERATIONS, MAX_XML_PROFILE_BYTES,
};
