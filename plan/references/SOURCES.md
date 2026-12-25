# WinLook Technical Source Ledger

Last verified: 2026-11-24. These citations support platform or upstream-project claims; they do not prove that WinLook code has been implemented or tested.

## Rust / UI runtime / hosted toolchains

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| RUST-001 | [Rust MSVC target support](https://doc.rust-lang.org/rustc/platform-support/windows-msvc.html) | Standard `*-pc-windows-msvc` target requires Windows 10+ client installs | Does not mean every Win10 API is available; verify imported APIs independently |
| RUST-002 | [Rust Windows 7 MSVC target](https://doc.rust-lang.org/rustc/platform-support/win7-windows-msvc.html) | Win7 MSVC triples exist as Tier 3 and are not shipped as prebuilt rustup components | Requires custom Rust build / build-std; not an automatic stable installation |
| TAURI-001 | [Tauri 2.12 announcement](https://v2.tauri.app/blog/tauri-2.12/) | Tauri 2.12 raises MSRV to 1.90 and drops official Windows 7 support | Use a different backend for the Win7 baseline |
| TAURI-002 | [Tauri WebView versions](https://tauri.app/reference/webview-versions/) | Tauri uses platform WebViews, including system WebView2 on Windows | Runtime/system package requirements remain platform-dependent |
| BUILD-011 | [GitHub Actions runner images](https://github.com/actions/runner-images) | `windows-2022` is the VS 2022 image; `windows-2025-vs2026` is the VS 2026 image | Image contents change; validate exact VS/SDK components in the workflow |
| BUILD-012 | [Windows 2022 hosted image inventory](https://github.com/actions/runner-images/blob/main/images/windows/Windows2022-Readme.md) | VS 2022 hosted image includes Windows SDK 10.0.19041 and matching compiler tools | Current image inventory checked 2026-11-13; versions can change |
| BUILD-013 | [Windows 2025 VS 2026 hosted image inventory](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-VS2026-Readme.md) | Dedicated hosted image provides VS 2026 and Windows 11 SDK 26100 | Current image inventory checked 2026-11-13; versions can change |

## Microsoft Windows / Win32

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| MSAA-001 | [Active Accessibility supported platforms](https://learn.microsoft.com/en-us/windows/win32/winauto/supported-platforms) | MSAA versions included with Win95/98/Me/NT4/2000/XP/Vista/7; Win95 requires 1.3 RDK | Does not prove every WinEvent API exists in each base OS |
| WIN-001 | [SetWinEventHook](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook) | Minimum client Windows 2000; Active Accessibility 1.3 RDK for Windows 95 and NT4 SP6+ | RDK route requires separate installation/testing |
| WIN-002 | [AnimateWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-animatewindow) | Show/hide effects; minimum client Windows 2000 | Not available as a Win95 dependency |
| WIN-003 | [WinEvent event constants](https://learn.microsoft.com/en-us/windows/win32/winauto/event-constants) | System and object-level event identifiers, including foreground, object create/destroy/show/location-change and minimize/restore | Object-level notifications are element-specific; explicitly resized child windows can also produce EVENT_OBJECT_LOCATIONCHANGE notifications |
| WIN-004 | [WINEVENTPROC callback contract](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nc-winuser-wineventproc) | hwnd may be NULL if no window is associated; idObject identifies the object and CHILDID_SELF means the event was raised by that object itself | Traton rejects null HWNDs and filters selected object-level events to OBJID_WINDOW / CHILDID_SELF; this does not establish a parent/root relationship |
| DWM-001 | [DwmIsCompositionEnabled](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmiscompositionenabled) | DWM API minimum Vista; query composition state | Windows 8+ always on; manifest compatibility affects return behaviour |
| DWM-002 | [Windows 8 DWM always on](https://learn.microsoft.com/en-us/windows/compatibility/desktop-window-manager-is-always-on) | DWM cannot be disabled by apps/users in Windows 8; composition is core | Windows 8 platform-specific documentation |
| DCOMP-001 | [IDCompositionDesktopDevice](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nn-dcomp-idcompositiondesktopdevice) | DirectComposition Win32 desktop interface; minimum Windows 8.1 | Does not imply this interface exists on Windows 8 |
| VDESK-001 | [IVirtualDesktopManager](https://learn.microsoft.com/en-us/windows/desktop/api/shobjidl_core/nn-shobjidl_core-ivirtualdesktopmanager) | Windows 10 interface for window virtual desktop interaction | Not a complete create/switch API |
| VDESK-002 | [MoveWindowToDesktop](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ivirtualdesktopmanager-movewindowtodesktop) | Moving top-level HWND to a desktop; minimum Windows 10 | Method-specific contract |
| MIT-001 | [PROCESS_MITIGATION_DYNAMIC_CODE_POLICY](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-process_mitigation_dynamic_code_policy) | ProhibitDynamicCode prevents dynamic code generation or executable-code modification; minimum Windows 8.1 | One mitigation type; query actual target |
| SVC-001 | [Service changes for Windows Vista](https://learn.microsoft.com/en-us/windows/win32/services/service-changes-for-windows-vista) | Session 0 reserved for services/non-interactive processes from Vista | Critical to BGW/Service/UI placement |
| WTS-001 | [WTSRegisterSessionNotification](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsregistersessionnotification) | Registers a window for session-change notifications delivered as WM_WTSSESSION_CHANGE | Minimum client Vista; unregister before destroying the registered window |
| WTS-002 | [WM_WTSSESSION_CHANGE](https://learn.microsoft.com/en-us/windows/win32/termserv/wm-wtssession_change) | Message delivered to windows registered for session-change events | Not a universal Win95-to-Win11 event source |
| SESSION-001 | [Desktops](https://learn.microsoft.com/en-us/windows/desktop/winstation/desktops) | Default, ScreenSaver and Winlogon desktop roles; Winlogon desktop access is restricted | Security boundary reference; does not provide WinLook access |
| SHELL-001 | [Windows Shell interfaces](https://learn.microsoft.com/en-us/windows/win32/shell/interfaces) | Overview of Shell COM interfaces for file/desktop integration | Each interface has its own minimum OS and behaviour |
| SHELL-002 | [Shell links and shortcuts](https://learn.microsoft.com/en-us/windows/win32/shell/links) | Shell link model and shortcut integration | Does not imply a universal running-taskbar icon replacement API |
| DWM-003 | [DWM overview](https://learn.microsoft.com/en-us/windows/win32/dwm/dwm-overview) | DWM compositor architecture | Vista+; retain fallback on older systems |
| DWM-004 | [DWM window attributes](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute) | Supported DWM window attributes | Attribute support differs by Windows release |

## Audio and media

| ID | Source | Claim supported | Scope / limit |
|---|---|---|---|
| AUDIO-001 | [IAudioSessionManager](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nn-audiopolicy-iaudiosessionmanager) | Core Audio session manager baseline | Vista minimum; distinct from IAudioSessionManager2 |
| AUDIO-002 | [IAudioSessionManager2](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nn-audiopolicy-iaudiosessionmanager2) | Audio-session enumeration and notifications | Windows 7 minimum |
| AUDIO-003 | [ISimpleAudioVolume](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nn-audioclient-isimpleaudiovolume) | Shared-mode audio-session volume and mute | Does not control exclusive-mode streams |
| AUDIO-004 | [IAudioEndpointVolume](https://learn.microsoft.com/en-us/windows/win32/api/endpointvolume/nn-endpointvolume-iaudioendpointvolume) | Audio endpoint master volume/mute | Vista minimum |
| AUDIO-005 | [IAudioSessionManager2::GetSessionEnumerator](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessionmanager2-getsessionenumerator) | Creates a session enumerator for the current audio session manager | The enumerator may miss sessions created around enumeration time; maintain the live list using session notifications |
| MEDIA-001 | [GSMTC session manager](https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessionmanager) | System media-session discovery and change events | Windows 10 version 1809 / build 17763 |
| MEDIA-002 | [GSMTC session](https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssession) | Source app ID, transport requests, timeline and events | Provider may omit metadata or decline commands |
| MEDIA-003 | [GSMTC media properties](https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessionmediaproperties) | Audio/video type, metadata and provider thumbnail | Source-session supplied; completeness is not guaranteed |
| MEDIA-004 | [GSMTC timeline properties](https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessiontimelineproperties) | Position and seek timeline information | Use only when exposed by the session |
| MEDIA-005 | [GSMTC session manager](https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessionmanager) | Access to the system media-session manager | Declares the `globalMediaControl` capability requirement; Windows 10 version 1809+ |

## File Explorer and Shell customization

| ID | Source | Claim supported | Scope / limit |
|---|---|---|---|
| SHELL-003 | [Shell namespace extensions](https://learn.microsoft.com/en-us/windows/win32/shell/nse-works) | Namespace extension provides its own virtual folder; its view is highly customizable while tree-view control is limited | Not a global Explorer skin |
| SHELL-004 | [Implementing a folder view](https://learn.microsoft.com/en-us/windows/win32/lwef/nse-folderview) | IShellView supplies a child view and can contribute folder-specific menu/toolbar/status behaviour | Custom view trade-offs versus default DefView must be evaluated |
| SHELL-005 | [IShellView](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ishellview) | Namespace folder-view interface | Windows XP minimum |
| SHELL-006 | [File Explorer context-menu integration](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/integrate-packaged-app-with-file-explorer) | IExplorerCommand registration and modern context-menu requirements | Modern menu registration has package identity/manifest requirements |
| SHELL-007 | [Windows 11 context-menu developer guidance](https://blogs.windows.com/windowsdeveloper/2021/07/19/extending-the-context-menu-and-share-dialog-in-windows-11/) | Describes Windows 11 modern context-menu grouping and developer extension direction | Not a universal menu chrome customization API |
| SHELL-008 | [Windhawk File Explorer Styler](https://windhawksoftware.com/mods/windows-11-file-explorer-styler/) | Third-party demonstration of selected Explorer surface styling | Feasibility example only; not a Microsoft API or universal support guarantee |
| SHELL-009 | [IExplorerCommand](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-iexplorercommand) | Explorer command-extension interface | Documented minimum client is Windows Vista; API minimum is separate from Windows 11 package-identity/manifest registration |

## Language and Windows target support

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| TOOLCHAIN-001 | [Rust MSVC target support](https://doc.rust-lang.org/rustc/platform-support/windows-msvc.html) | Official Rust/MSVC Windows target support floor | Windows 10+ for client installs; this is toolchain documentation, not a WinLook runtime test |
| TOOLCHAIN-002 | [Rust GNU target support](https://doc.rust-lang.org/rustc/platform-support/windows-gnu.html) | Current documentation state for Rust GNU Windows targets | Page is a stub with no target maintainers and no supported old-client minimum; not evidence of pre-Windows-10 support |


| CPU-001 | [Windows thread-pool creation](https://learn.microsoft.com/en-us/windows/win32/api/threadpoolapiset/nf-threadpoolapiset-createthreadpool) | A Windows thread pool can be configured with explicit minimum/maximum thread counts and has its own lifecycle | Windows Vista+; actual scheduling remains owned by Windows |
| CPU-002 | [Job Object CPU rate control](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_cpu_rate_control_information) | Job Objects expose weight-based, hard-cap and min/max CPU-rate control modes | Hard-cap can stop all threads in a job for the rest of a scheduling interval; use only for WinLook-owned helper jobs, not as a default UI throttle |
| GPU-001 | [DXGI_QUERY_VIDEO_MEMORY_INFO](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/ns-dxgi1_4-dxgi_query_video_memory_info) | OS reports per-process GPU memory budget, usage, available reservation and current reservation | The budget is the target; exceeding it can cause stutter/eviction pressure |
| GPU-002 | [IDXGIAdapter3::QueryVideoMemoryInfo](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/nf-dxgi1_4-idxgiadapter3-queryvideomemoryinfo) | Budget query is per node and local/non-local memory segment | Adapter/node/segment identity must remain separate |
| GPU-003 | [IDXGIAdapter3::SetVideoMemoryReservation](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/nf-dxgi1_4-idxgiadapter3-setvideomemoryreservation) | Reservation communicates an application's minimum memory need to the OS | A hint, not a guaranteed private VRAM partition or an increased budget |
| GPU-004 | [Video-memory budget-change notification](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/nf-dxgi1_4-idxgiadapter3-registervideomemorybudgetchangenotificationevent) | DXGI can signal a CPU event when the video-memory budget changes | Unregister notification handles during adapter/device shutdown |
| GPU-005 | [D3D12 residency](https://learn.microsoft.com/en-us/windows/win32/direct3d12/residency) | DXGI reservation is a minimum-working-set hint and does not increase the application's normal budget | Reservation may not be available when the app is not foreground; still handle budget and residency changes |

## Vector graphics and SVG

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| SVG-001 | [SVG 2 Paths](https://www.w3.org/TR/SVG/paths.html) | Path geometry, subpaths, current-point behavior and the path-data grammar | Parser must implement repeated groups, relative coordinates, arcs and specified error behavior |
| SVG-002 | [SVG 2 Rendering Model](https://www.w3.org/TR/SVG/render.html) | Overall/group opacity is distinct from fill-opacity, stroke-opacity and stop-opacity | Group opacity must be applied at the group compositing boundary |
| SVG-003 | [Direct2D SVG support](https://learn.microsoft.com/en-us/windows/win32/direct2d/svg-support) | Windows 10 Creators Update and newer Direct2D can render a documented subset of SVG 1.1 elements and presentation attributes | Not full SVG; unsupported elements/attributes are ignored by Direct2D, so WinLook needs its own feature report and fallback policy |
| VECTOR-001 | [Direct2D geometries overview](https://learn.microsoft.com/en-us/windows/win32/direct2d/direct2d-geometries-overview) | Direct2D provides path, primitive, composite and transformed geometry; geometry can be reused and used for hit/clip regions | Device-independent geometry must remain separate from device-dependent renderer resources |
| COMPOSITION-001 | [DirectComposition best practices](https://learn.microsoft.com/en-us/windows/win32/directcomp/best-practices-for-directcomposition) | Device loss requires validation/recovery; create only needed visuals and remove hidden visuals instead of setting opacity to zero | Microsoft recommends Windows.UI.Composition instead of DirectComposition for Windows 10 app composition; validate the chosen Windows 10 path |

## Legacy toolchain

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| OW-001 | [Open Watcom Linker Guide](https://open-watcom.github.io/open-watcom-v2-wikidocs/lguide.html) | Distinct Win95 x86 and NT/Win32 targets | Toolchain target availability is not runtime proof |

## Third-party project references

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WINDHAWK-001 | [Windhawk injection targets](https://github.com/ramensoftware/windhawk/wiki/Injection-targets-and-critical-system-processes) | Injection targeting, early-load rationale, exclusion lists and compatibility tradeoffs | Design reference only; do not copy its defaults without review |
| WINDHAWK-002 | [Windhawk repository](https://github.com/ramensoftware/windhawk) | Upstream project source | Pin specific tag/commit before relying on implementation internals |
| HYPR-001 | [Hyprland](https://hypr.land/) | Window manager/compositor project identity | Inspiration only, not Windows compatibility evidence |
| HYPR-002 | [Hyprland window rules](https://wiki.hypr.land/Configuring/Basics/Window-Rules/) | Window rule concepts | Do not copy syntax as WinLook contract |
| HYPR-003 | [Hyprland workspace rules](https://wiki.hypr.land/Configuring/Workspace-Rules/) | Workspace rule concepts | Design reference only |
| RAIN-001 | [Rainmeter documentation](https://docs.rainmeter.net/) | Rainmeter configuration/runtime concepts | Parsing .rmskin is not full runtime compatibility |
| RAIN-002 | [Rainmeter source](https://github.com/rainmeter/rainmeter) | Upstream implementation | GPL-2.0 project; respect project and asset licensing; pin commit when citing internals |
| RAIN-003 | [Distributing Skins (.rmskin)](https://docs.rainmeter.net/manual/distributing-skins/) | .rmskin is a modified ZIP with package metadata/integrity data; renaming a ZIP is not equivalent | Rainmeter package specification; inspect version-specific metadata |
| RAIN-004 | [Installing Skins](https://docs.rainmeter.net/manual/installing-skins/) | Skin packages may contain skins, layouts and architecture-specific plugins | Does not imply WinLook implements the Rainmeter runtime |

## Ledger rules

For every new source record its exact claim, publisher, affected version, last-verified date and confidence. Separate documentation-verified facts from runtime tests. Pin a commit/tag when describing upstream internals. Do not promote an inferred behaviour into fact without evidence.

## Open research

Win9x toolchain/runtime combinations; safe desktop icon suppression/recovery; process creation/injection compatibility; legacy display APIs; desktop wallpaper placement without Explorer modification; modern DWM/DirectComposition differences; WLWM workspace APIs beyond the public IVirtualDesktopManager interface; OS-specific lock/session event mechanisms for pre-Vista systems; exact Rainmeter package metadata and runtime emulation scope.

## UI design references

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| UI-001 | [WinToys screenshots](https://freesoft-100.com/screen/ss-wintoys.html) | Example of a Windows utility organized around a persistent navigation menu and focused category pages | Visual/information-architecture reference only; not a source to copy and not evidence of WinLook implementation |
| UI-002 | [WinToys feature overview and screenshots](https://www.computerbild.de/artikel/Tipps-Windows-Wintoys-Kostenloses-Tuning-Tool-fuer-Windows-11-und-10-045b07f-35673881.html) | Illustrates grouped Apps, Services, Performance, Health and Optimization areas in a single utility | Third-party overview; UI direction reference only |
| UI-003 | [Microsoft Windows app design basics](https://learn.microsoft.com/en-us/windows/apps/design/basics/) | Windows guidance for navigation, commands, content hierarchy, spacing and control grouping | General design guidance; does not select WinLook's UI framework or guarantee legacy API availability |



## Modern WinUI / Rust UI research

| ID | Source | Claim supported | Scope / limit |
|---|---|---|---|
| UI-001 | [WinUI 3 overview](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/) | WinUI 3 is Microsoft's native desktop UI framework with Fluent controls and XAML programming model | Windows App SDK; not a Win95 option; minimum OS is documented separately |
| UI-002 | [Windows developer FAQ](https://learn.microsoft.com/en-au/windows/apps/get-started/windows-developer-faq) | Windows App SDK supports desktop apps down to Windows 10 version 1809 (build 17763); Microsoft recommends WinUI 3 for new general-purpose Windows desktop apps | Exact API support still varies by OS/build; does not certify WinLook performance |
| UI-003 | [windows-reactor documentation](https://github.com/microsoft/windows-rs/blob/master/docs/crates/windows-reactor.md) | Rust library backed by native WinUI 3; declarative components/state; docs cover NavigationView, controls, UI Automation modifiers, virtualization, dialogs and composition | Upstream library; API and release versions must be pinned and tested |
| UI-004 | [windows-reactor README](https://github.com/microsoft/windows-rs/blob/master/crates/libs/reactor/readme.md) | Typed Rust component/message model and native WinUI controls | Upstream example, not WinLook code |
| UI-005 | [windows-reactor-setup guide](https://github.com/microsoft/windows-rs/blob/master/docs/crates/windows-reactor-setup.md) | Framework-dependent and self-contained Windows App SDK deployment options; setup helper is a build dependency for self-contained staging | Packaging choice affects install prerequisites and output size; measure before release |
| UI-006 | [Rust for Windows August 2026 release notes](https://github.com/microsoft/windows-rs/issues/4867) | Windows Reactor stable 0.100 release family uses Rust 1.95 MSRV and initially targets Windows App SDK 2.4.0 | Stable release facts; this is not the preview API used by the current prototype |
| UI-008 | [windows-reactor-pre 0.107.1](https://docs.rs/windows-reactor-pre/0.107.1/windows_reactor/) | Preview API used by the current WinLook shell; exposes the newer NavigationView/TitleBar/component APIs | Explicitly preview; public APIs may change. Keep the dependency behind wl_ui and pin exactly |
| UI-007 | [windows-rs dependency pins](https://github.com/microsoft/windows-rs/blob/master/docs/dependencies.md) | Current upstream development metadata/runtime pin is Windows App SDK 2.5.1 | Current upstream source may be newer than the published 0.100.0 crate; pin matching crate/setup/runtime versions together |

Implementation consequence: prototype Win10/Win11 Manager UI with the published Windows Reactor release family, but treat cold start, idle CPU, private bytes, navigation latency, accessibility and low-end hardware behaviour as WinLook-specific acceptance tests. The Win95 C UI remains a separate native compatibility implementation.

## Build, workflow and security tooling research — 2026-11-11

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| BUILD-001 | [Open Watcom 2.0 C/C++ Getting Started](https://open-watcom.github.io/open-watcom-v2-wikidocs/c_readme.html) | Open Watcom 2.0 supports 32-bit Windows 95/98/Me targets and Linux host development | Establishes target availability, not WinLook compatibility or an unattended installer CLI |
| BUILD-002 | [Open Watcom C/C++ User Guide](https://open-watcom.github.io/open-watcom-v2-wikidocs/cguide.html) | WCC386 is the 32-bit x86 compiler; command-line target options and compiler invocation are documented | Exact WinLook Makefile/compiler flags still need a tested project |
| BUILD-003 | [Official Open Watcom 2026-11-01 release assets](https://github.com/open-watcom/open-watcom-v2/releases/tag/2026-11-01-Build) | Official Linux x64 installer asset and release SHA-256 metadata are published | WinLook pins the asset digest. The public guide does not establish the -s/--install-dir flags; the Python runner does not execute guessed options |
| BUILD-004 | [actionlint configuration](https://github.com/rhysd/actionlint/blob/main/docs/config.md) | Custom self-hosted runner labels are configured in .github/actionlint.yaml under self-hosted-runner.labels | The workflow branch declares only the WinLook-specific open-watcom label |
| BUILD-005 | [CodeQL supported languages](https://codeql.github.com/docs/codeql-overview/supported-languages-and-frameworks/) | CodeQL supports C/C++, Rust, Python and GitHub Actions workflow analysis | Source scanning is not a substitute for compilation, tests, fuzzing or runtime validation |
| BUILD-006 | [CodeQL build modes for compiled languages](https://docs.github.com/en/code-security/reference/code-scanning/codeql/build-options-for-compiled-languages) | C/C++ and Rust support build-mode none without a complete project build | Useful for early source scanning; completeness can differ from a full extracted build |
| BUILD-007 | [Gitleaks usage](https://github.com/gitleaks/gitleaks/blob/master/README.md) | Current v8 command surface uses git, dir and stdin scanning modes; git scans repository history | WinLook scans full reachable history with redacted results and a pinned binary |
| BUILD-008 | [Gitleaks v8.30.1 release](https://github.com/gitleaks/gitleaks/releases/tag/v8.30.1) | Official release asset and SHA-256 digest are available | WinLook verifies the Linux x64 archive digest before extraction |
| BUILD-009 | [actions/checkout v7.0.1](https://github.com/actions/checkout/releases/tag/v7.0.1), [setup-python v7.1.0](https://github.com/actions/setup-python/releases/tag/v7.1.0), [cache v6.1.0](https://github.com/actions/cache/releases/tag/v6.1.0), [upload-artifact v7.0.2](https://github.com/actions/upload-artifact/releases/tag/v7.0.2), [download-artifact v8.0.2](https://github.com/actions/download-artifact/releases/tag/v8.0.2) | Current official GitHub Actions release versions used by this workflow branch, checked 2026-11-11 | Each use is pinned to its resolved commit SHA in the YAML; hosted runner compatibility still applies |
| BUILD-010 | [CodeQL Action v4.39.3](https://github.com/github/codeql-action/releases/tag/v4.39.3), [Dependency Review v5.0.0](https://github.com/actions/dependency-review-action/releases/tag/v5.0.0) | Current security action versions used by the branch, checked 2026-11-11 | Pinned commit SHAs are recorded in security.yml; CodeQL build-mode none is source analysis, not a compiled build |

Implementation consequence: C and Rust share the build/ root but keep outputs and compiler caches distinct. Cargo outputs use build/rust/, Cargo's registry/Git and optional sccache use build/.rcache/, CMake outputs use build/c/, and ccache uses build/.Ccache/. This directory arrangement is a WinLook repository contract, not a requirement imposed by the upstream tools.


## UI theme and styling implementation

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| UI-GDI-001 | [CreateSolidBrush](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-createsolidbrush) | Creates native solid brushes for Win32 control/window surfaces; brush resources are released with DeleteObject | GDI; the API page currently lists Windows 2000 Professional as the minimum supported client; older OS runtime compatibility must be validated separately |
| UI-GDI-002 | [CreateFontW](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-createfontw) | Creates a logical GDI font from size, weight and family parameters | Actual font substitution depends on installed fonts; renderer uses the target platform's native font mapper |
| UI-GDI-003 | [SetTextColor](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-settextcolor), [SetBkColor](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-setbkcolor) | Sets text and background colors on a device context | GDI drawing properties; not a general CSS/style engine |
| UI-GDI-004 | [FillRect](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-fillrect) | Fills the client background using a logical brush | User32; uses a supplied GDI brush handle |
| UI-GDI-005 | [DeleteObject](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-deleteobject) | Releases GDI brushes and fonts owned by the backend | Do not delete objects while selected into a device context |
| TAURI-003 | [Tauri 2.12.5 WebviewWindowBuilder initialization_script](https://docs.rs/tauri/2.12.5/tauri/webview/struct.WebviewWindowBuilder.html#method.initialization_script) | Initialization script executes after the global object exists and before HTML parsing/other page scripts | Main-frame script; host frontend and permissions remain application-owned |


## WLDE desktop presentation research — 2026-11-14

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-001 | [IDesktopWallpaper::SetWallpaper](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-idesktopwallpaper-setwallpaper) | The documented Windows desktop wallpaper interface accepts a monitor ID and static wallpaper path | Windows 8+ desktop API; setting a file path is not an animated frame-surface or decoder API |
| WLDE-002 | [IDesktopWallpaper interface](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-idesktopwallpaper) | Provides per-monitor desktop wallpaper management and monitor geometry information | Establishes static wallpaper management/topology access, not a supported custom surface behind desktop icons |
| WLDE-003 | [Windows.UI.Composition visual layer](https://learn.microsoft.com/en-us/windows/apps/develop/ui/visual-layer/) | Provides visual composition primitives for application UI | App visual composition alone does not establish a desktop wallpaper-layer attachment or Explorer icon ordering contract |

Implementation consequence: keep static wallpaper path management and animated desktop presentation as separate adapter capabilities. Do not treat a composition API as proof of desktop-layer placement, and do not depend on undocumented WorkerW/Progman parenting without an independently reviewed/recoverable OS contract.


## Wallpaper Store and Wallpaper Engine integration — 2026-11-14

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WSTORE-001 | [Wallpaper Engine command-line controls](https://help.wallpaperengine.io/en/functionality/cli.html) | An already-running Wallpaper Engine instance can receive -control openWallpaper -file to open a project.json or supported media path; an optional zero-based -monitor selects a monitor | The executable is wallpaper32.exe or wallpaper64.exe; this is an external-app bridge, not a native WLDE renderer |
| WSTORE-002 | [Wallpaper Engine Steam Workshop backup guide](https://help.wallpaperengine.io/en/steam/backup.html) | Steam Workshop files for Wallpaper Engine use app ID 431960 in steamapps/workshop/content/431960 | The bridge reads this directory only; Steam retains subscription/download ownership, and the directory must not be manually deleted |
| WSTORE-003 | [Openverse documentation](https://docs.openverse.org/) and [Terms of Service](https://docs.openverse.org/terms_of_service) | Openverse is a search engine/API for openly licensed media; clients must respect API limits and content-level license/attribution conditions | Openverse says it does not verify license claims; clients must check the source work and must not scrape the catalogue |
| WSTORE-004 | [Wikimedia Commons reuse licenses](https://commons.wikimedia.org/wiki/Commons:Reusing_content_outside_Wikimedia/licenses/en) | Reuse terms are listed on each file's description page; CC-BY and CC-BY-SA require attribution, with share-alike conditions for CC-BY-SA derivatives | Licensing is item-specific; follow the full file-page license |
| WSTORE-005 | [NASA Images and Media Guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/) | NASA media is generally reusable under stated conditions, but third-party copyrighted media may be included and NASA identifiers/endorsement are restricted | Check the credit/rights notice on every item; do not imply NASA endorses WinLook |

Implementation consequence: keep provider browsing separate from asset installation. A provider-level Free marker is discovery metadata, not a blanket right to copy/redistribute the media. Preserve creator/source/license/attribution in any later library importer and never mirror Steam Workshop data into the WinLook catalogue without rights to do so.


## Win32 monitor snapshot adapter — 2026-11-14

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-004 | [EnumDisplayMonitors](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-enumdisplaymonitors) | Enumerates monitor handles and calls a host-supplied callback; the null HDC/null clipping-rectangle form covers the virtual desktop | The API can include invisible mirroring pseudo-monitors; filter them separately |
| WLDE-005 | [EnumDisplayDevicesW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-enumdisplaydevicesw), [DISPLAY_DEVICEW](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/ns-wingdi-display_devicew) | Enumerates display devices; desktop-attached state can be selected and the mirroring-driver flag identifies pseudo devices | Device-name strings identify the current GDI display device, not a permanent hardware identity |
| WLDE-006 | [MONITORINFO](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-monitorinfo), [MONITORINFOEXW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-monitorinfoexw) | Provides monitor/work-area rectangles in virtual-screen coordinates, primary-display flag and the GDI monitor device name | Secondary monitor coordinates may be negative; set cbSize to the full structure size before GetMonitorInfo |

Implementation consequence: keep enumeration synchronous and bounded, then let the host event loop refresh snapshots on display/device topology notifications. Do not persist GDI names as durable monitor identities and do not introduce a polling thread.


## WLDE adaptive icons and Explorer Desktop Bridge — 2026-11-14

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-007 | [Android adaptive icon design](https://developer.android.com/develop/ui/compose/system/icon_design_adaptive) | Adaptive icons use separate foreground/background layers, may provide a monochrome layer for themed icons, and reserve an inner safe region within a larger masked tile | WinLook borrows the presentation model; this is not an Android runtime dependency or an exact Android resource format |
| WLDE-008 | [Working with Shell Extensions](https://learn.microsoft.com/en-us/windows/win32/shell/shell-exts) | Shell extension handlers include shortcut-menu, icon/thumbnail/preview and other Shell integration types; handlers are in-process COM DLLs loaded into Explorer or another Shell host | A crash/hang in an extension can crash/hang the hosting Shell process; threading model and per-monitor DPI require care |
| WLDE-009 | [Windows Shell Namespace Extensions](https://learn.microsoft.com/en-us/windows/win32/shell/nse-works), [IShellFolder::CreateViewObject](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellfolder-createviewobject) | Namespace extensions can supply custom folder views and Shell objects for their own virtual namespace | This does not make a namespace extension a universal replacement for the existing desktop or arbitrary filesystem folder views |
| WLDE-010 | [Debugging with the Shell](https://learn.microsoft.com/en-us/windows/win32/shell/debugging-with-the-shell) | Windows supports a separate Explorer desktop-process mode to isolate Shell extension testing from the active desktop/taskbar process | Development/testing aid only; verify exact target-version behaviour |

Implementation consequence: BGW always owns and initializes the Explorer Desktop Bridge when Explorer owns the desktop. The implementation uses version-specific Shell interfaces and controlled runtime hooks only where required. The Explorer executable on disk is never patched or replaced; DWM remains intact. A failure must restore native icon presentation and fall back without modifying user items.


## WLDE Explorer desktop-host discovery — 2026-11-14

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-011 | [GetShellWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getshellwindow), [GetWindowThreadProcessId](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowthreadprocessid) | The Shell desktop window can be resolved and mapped to its creating process/thread | Both are documented from Windows 2000; this only identifies the Shell desktop window owner, not every Explorer folder window |
| WLDE-012 | [QueryFullProcessImageNameW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-queryfullprocessimagenamew) | Returns the full process executable path for a queried process | Vista+ API; do not import as a baseline for Windows 2000/XP or older |
| WLDE-013 | [ProcessIdToSessionId](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-processidtosessionid) | Resolves the Remote Desktop Services session associated with a PID | Vista+ API; compare against BGW's own session |
| WLDE-014 | [GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes) | Returns process creation time as FILETIME | Available from XP; creation time helps distinguish PID reuse |

Implementation consequence: the modern Rust probe is Vista+ because it depends on QueryFullProcessImageNameW and ProcessIdToSessionId. Older Shell generations require a separate classic adapter. PID alone is not a stable Explorer identity; pair it with session and process creation time.


## WLDE desktop-host process discovery — 2026-11-14

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-015 | [Process Security and Access Rights](https://learn.microsoft.com/en-us/windows/win32/procthread/process-security-and-access-rights), [ProcessIdToSessionId](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-processidtosessionid), [QueryFullProcessImageNameW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-queryfullprocessimagenamew), [GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes) | The adapter must open the target with PROCESS_QUERY_INFORMATION for session lookup; this right also implies the limited-query right needed by image-path lookup, and permits reading process creation time | Query-only access; it does not request VM read/write, thread creation, termination or process modification. The composed probe remains Vista+ because ProcessIdToSessionId and QueryFullProcessImageNameW are Vista+ |


## WLDE BGW host-monitor loop — 2026-11-15

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-016 | [WaitForSingleObject](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitforsingleobject), [Process Security and Access Rights](https://learn.microsoft.com/en-us/windows/win32/procthread/process-security-and-access-rights) | A process handle can be waited on until it becomes signaled; the handle must include SYNCHRONIZE | The BGW monitor thread does not create windows or own a message loop. The wait is bounded to five seconds so it can revalidate the current Shell desktop owner |
| WLDE-017 | [OutputDebugStringW](https://learn.microsoft.com/en-us/windows/win32/api/debugapi/nf-debugapi-outputdebugstringw) | Emits a string to the system debugger when one is active | Used only as initial prototype diagnostics; not a persistent log or guaranteed user-visible status channel |

The monitor requests PROCESS_QUERY_INFORMATION for process/session/time queries
and SYNCHRONIZE for process waiting. It does not request memory-read/write,
thread-creation, termination or process-modification access. While no
compatible Explorer-owned desktop is available, BGW retries discovery every
two seconds. It drops the old process handle before rediscovery.


## WLDE adaptive application-icon composition — 2026-11-15

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-018 | [Creating Shell Extension Handlers](https://learn.microsoft.com/en-us/windows/win32/shell/handlers), [How to Create Icon Handlers](https://learn.microsoft.com/en-us/windows/win32/shell/how-to-create-icon-handlers) | The Shell supports per-file icon handlers using IExtractIconA/W. The handler is asked for icon location and can return an icon handle when extraction is needed | This describes supported Shell integration points; it does not provide a universal custom desktop-view hook or prove every shortcut can be customized independently |
| WLDE-019 | [Working with Shell Extensions](https://learn.microsoft.com/en-us/windows/win32/shell/shell-exts), [Registering Shell Extension Handlers](https://learn.microsoft.com/en-us/windows/win32/shell/reg-shell-exts) | Shell extension handlers execute in-process in Explorer/other Shell hosts; a crashing or hanging extension can crash/hang the host. Shell view extensions must use Apartment threading and handle per-monitor DPI | Future native adapters must remain short/bounded, use the correct COM apartment and fail closed; the portable compositor itself does not execute inside Explorer |
| WLDE-020 | [About Icons](https://learn.microsoft.com/en-us/windows/win32/menurc/about-icons) | Shell icon lists expose different logical sizes and DPI-aware icon sizes; the extra-large desktop list scales with DPI while the 256 px jumbo list is fixed | The adapter chooses output dimensions for the target Shell list/monitor DPI and caches by DPI/output size; renderer output is bounded to 512 px |

The Rust renderer accepts caller-decoded RGBA image views and returns a bounded,
cacheable app-icon bitmap. The C89 renderer writes to a caller-owned buffer and
does not allocate. Neither implementation opens icon files, registers Shell
handlers, mutates shortcut/executable resources or changes Explorer state.


## WLDE read-only desktop filesystem inventory — 2026-11-15

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-021 | [KNOWNFOLDERID reference](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid) | `FOLDERID_Desktop` identifies the current user's Desktop folder; `FOLDERID_PublicDesktop` identifies the common Public Desktop folder. The documented GUIDs are used instead of hardcoded profile paths | These are filesystem Known Folders. They do not enumerate virtual Shell namespace objects or represent Explorer's active view/filter state |
| WLDE-022 | [SHGetKnownFolderPath](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shgetknownfolderpath), [Known Folders overview](https://learn.microsoft.com/en-us/windows/win32/shell/known-folders) | Resolves the current user's Known Folder path, replacing the older SHGetFolderPath API; the returned path buffer must be released with CoTaskMemFree | Vista+ API. This modern Rust adapter uses it for Win10/11. Legacy C adapters still need generation-specific APIs |

The inventory is one-level and read-only. It prefers filesystem object identity and uses explicitly marked opaque path hashes when a unique, single-link file ID is unavailable. Exact Shell desktop membership still requires an IShellFolder/IFolderView-backed adapter.




## WLDE read-only Shell desktop icon extraction — 2026-11-15

| ID | Source | Claim supported | Scope / consequence |
|---|---|---|---|
| WLDE-028 | [SHGetFileInfoW](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shgetfileinfow), [DestroyIcon](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-destroyicon) | `SHGFI_ICON` returns an HICON; `SHGFI_SHELLICONSIZE` requests a Shell-sized icon and `SHGFI_SMALLICON` selects the small variant. Microsoft says to call from a background thread and release returned icons with `DestroyIcon` | `pszPath` is documented as MAX_PATH-bounded; WinLook rejects inputs over 259 UTF-16 code units (excluding terminator). Modern filesystem-path bridge only. The API can involve Shell handler work, so extraction is not a UI-thread operation. WinLook wraps the HICON in an owned RAII object and has no effect on Explorer's icon registration |
| WLDE-029 | [GetIconInfo](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-geticoninfo) | Returns icon hotspot/type and creates mask/color bitmap handles. The caller must release the returned bitmaps using `DeleteObject` | WinLook uses the handles only to inspect dimensions, then releases both. It does not retain or modify the Shell source bitmaps |
| WLDE-030 | [GetObjectW](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-getobjectw) | Retrieves BITMAP metadata for an HBITMAP, including dimensions | Used to validate the native icon dimensions before bounded rasterization |
| WLDE-031 | [DrawIconEx](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-drawiconex) | `DI_NORMAL` draws an icon image and mask. A 32-bit alpha-blended icon uses `AC_SRC_OVER` and ignores the mask; other icons use AND then XOR raster operations | WinLook draws the icon over opaque black and white backgrounds to reconstruct static RGBA coverage. Pixels whose outputs imply screen-dependent inversion are rejected with `UnsupportedRasterOperation` |
| WLDE-032 | [CreateDIBSection](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-createdibsection), [Device-Independent Bitmaps](https://learn.microsoft.com/en-us/windows/win32/gdi/device-independent-bitmaps) | Creates a DIB whose pixel memory is directly accessible; a negative bitmap height creates a top-down DIB with the first row at the top | WinLook creates a 32-bpp top-down probe surface capped at 512×512 source pixels, reads its bytes and converts BGRA samples to tightly packed straight-alpha RGBA. The DIB is deselected before deletion |
| WLDE-033 | [ICONINFO](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-iconinfo) | A monochrome icon has a mask bitmap twice the icon height, with AND mask above XOR mask; a color icon has same-sized mask and color bitmaps | The dimension adapter uses this rule for monochrome HICON metadata; the rasterizer relies on DrawIconEx for the mask/ROP behaviour and refuses screen-dependent inversion output |
| WLDE-034 | [GdiFlush](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-gdiflush), [CreateDIBSection remarks](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-createdibsection) | A DIB section's directly accessible bits must be synchronized with GDI drawing; Microsoft requires flushing GDI before direct CPU access after drawing | WinLook calls `GdiFlush` after both DrawIconEx operations and before reading the DIB pointer. The selected bitmap is restored before deletion |

## WLDE stable Desktop filesystem identity — 2026-11-15

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-025 | [GetFileInformationByHandle](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getfileinformationbyhandle), [BY_HANDLE_FILE_INFORMATION](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/ns-fileapi-by_handle_file_information) | The returned structure supplies creation FILETIME and link count, which WinLook uses as additional validation around the preferred 128-bit file identity | Supported from Windows XP. FAT reports a link count of 1 and has variable file-ID/creation-time behavior; network filesystems may return partial information. Its legacy 64-bit file index is not used as WinLook's stable key because Microsoft does not guarantee uniqueness on ReFS |
| WLDE-026 | [CreateFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew) | `FILE_READ_ATTRIBUTES` requests metadata access; `FILE_FLAG_BACKUP_SEMANTICS` permits directory handles; `FILE_FLAG_OPEN_REPARSE_POINT` opens the reparse point itself rather than following its target | WinLook uses `OPEN_EXISTING` and share-read/write/delete. It reads no content and performs no mutation. If handle creation or metadata lookup fails, the adapter marks the ID as a path fallback. |
| WLDE-027 | [GetFileInformationByHandleEx](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getfileinformationbyhandleex), [FILE_ID_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info), [FILE_ID_128](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-file_id_128), [FILE_INFO_BY_HANDLE_CLASS](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ne-minwinbase-file_info_by_handle_class) | The `FileIdInfo` information class returns a 64-bit volume serial plus a 128-bit file identifier. Filesystems that do not support 128-bit IDs return a zero identifier, which must be ignored | `FileIdInfo` is unsupported before Windows 8; the modern Win10/11 adapter uses it and falls back when the ID is zero/unavailable. The 128-bit ID is combined with creation FILETIME; the ID is not promised permanent across deletion/recreation |

## WLDE filesystem Desktop change notifications — 2026-11-15

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-023 | [FindFirstChangeNotificationW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-findfirstchangenotificationw), [Obtaining Directory Change Notifications](https://learn.microsoft.com/en-us/windows/win32/fileio/obtaining-directory-change-notifications) | Opens a waitable notification handle for matching changes inside one directory. This implementation selects only file-name and directory-name changes so content writes do not cause unnecessary rescans. It does not identify which entry changed, so the host must re-enumerate | Non-recursive watcher only. The API does not report changes to the watched directory object itself. Minimum supported client is Windows XP, so this modern Rust adapter is for Win10/11; older C targets need a generation-specific watcher. Remote file systems may not reliably deliver notifications |
| WLDE-024 | [FindNextChangeNotification](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-findnextchangenotification), [FindCloseChangeNotification](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-findclosechangenotification), [WaitForMultipleObjects](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitformultipleobjects) | FindNext re-arms a signaled notification for a later wait; a successful re-arm must be followed by a wait before another re-arm. FindClose releases the handle. WaitForMultipleObjects can wait on multiple change-notification handles and returns the signaled object's index | BGW waits on at most two handles with a finite timeout. UNC roots retain a five-second snapshot fallback because remote notification delivery is not guaranteed. Long local/UNC paths use the documented extended-length prefix when the default MAX_PATH limit is exceeded |

The watcher is scoped to the current User/Public Desktop Known Folders, sets
bWatchSubtree=FALSE, and never examines file contents. Each signal causes a
fresh bounded one-level snapshot; it does not attempt to infer an exact file
operation from the coarse notification.


## WLDE Shell worker COM initialization — 2026-11-15

| ID | Source | Claim supported | Scope / consequence |
|---|---|---|---|
| WLDE-035 | [SHGetFileInfoW](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shgetfileinfow), [CoInitializeEx](https://learn.microsoft.com/en-us/windows/win32/api/combaseapi/nf-combaseapi-coinitializeex), [CoUninitialize](https://learn.microsoft.com/en-us/windows/win32/api/combaseapi/nf-combaseapi-couninitialize) | Microsoft requires COM initialization before calling SHGetFileInfoW. A successful CoInitializeEx call, including S_FALSE, must be balanced by exactly one CoUninitialize on the same thread | BGW's dedicated Shell icon worker initializes an STA apartment before accepting work and owns an RAII guard for its lifetime. Initialization failure prevents the worker from starting; no Shell calls are issued from the uninitialized thread |


## WLDE STA Shell worker message dispatch — 2026-11-15

| ID | Source | Claim supported | Scope / consequence |
|---|---|---|---|
| WLDE-036 | [Processes, Threads, and Apartments](https://learn.microsoft.com/en-us/windows/win32/com/processes--threads--and-apartments), [Single-Threaded Apartments](https://learn.microsoft.com/en-us/windows/win32/com/single-threaded-apartments), [PeekMessageW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-peekmessagew), [TranslateMessage](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-translatemessage), [DispatchMessageW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-dispatchmessagew) | STA threads must retrieve and dispatch their Windows message queue to receive cross-apartment COM calls. Microsoft recommends a message-aware wait rather than blocking indefinitely on a synchronization primitive | Superseded by WLDE-047: both BGW Shell workers now use a shared request-event/message-aware wait helper and pump the STA queue while idle and during result backpressure |

## WLDE write-ahead restoration journal durability — 2026-11-15

| ID | Source | Claim supported | Scope / consequence |
|---|---|---|---|
| WLDE-037 | [FlushFileBuffers](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers) | Flushes buffered information for a specified file to its device; the handle requires GENERIC_WRITE | The journal backend must flush each write-ahead state transition before the associated native side effect. The API documentation warns that frequent flushes can be inefficient, so flush at infrequent control-plane transaction boundaries. Device/filesystem power-loss guarantees still require target validation |
| WLDE-038 | [MoveFileExW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefileexw) | MOVEFILE_WRITE_THROUGH delays return until a move is performed on disk and documents flushing for copy/delete moves | This is a file-move behavior, not an append-record write-ahead protocol. Do not treat a temp rename alone as proof that a preceding journal record is durable |
| WLDE-039 | [ReplaceFileW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew) | The documented REPLACEFILE_WRITE_THROUGH flag is unsupported; ReplaceFileW can return specific errors when its internal rename/replace steps fail | Do not claim this flag supplies journal durability. Prefer a separately specified append/flush protocol and test failure/recovery boundaries |


## WLDE read-only Shell Desktop namespace inventory — 2026-11-16

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-040 | [SHGetDesktopFolder](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shgetdesktopfolder), [IShellFolder](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ishellfolder) | SHGetDesktopFolder returns the Desktop root IShellFolder interface used to access the Shell namespace | The root namespace is not a snapshot of the desktop view's current IFolderView visibility/order/position state |
| WLDE-041 | [IShellFolder::EnumObjects](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellfolder-enumobjects), [SHCONTF](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/ne-shobjidl_core-_shcontf), [IShellFolder::GetAttributesOf](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellfolder-getattributesof), [SFGAO](https://learn.microsoft.com/en-us/windows/win32/shell/sfgao) | EnumObjects returns a releasable IEnumIDList enumerator; hwnd=NULL suppresses provider prompts; returned child PIDLs are single-level relative identifiers suitable for GetAttributesOf | Enumeration is top-level only, not a recursive namespace walk. The current flags include folders/nonfolders but do not request hidden items |
| WLDE-042 | [IShellFolder::GetDisplayNameOf](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellfolder-getdisplaynameof), [STRRET](https://learn.microsoft.com/en-us/windows/win32/api/shtypes/ns-shtypes-strret), [StrRetToBufW](https://learn.microsoft.com/en-us/windows/win32/api/shlwapi/nf-shlwapi-strrettobufw) | GetDisplayNameOf returns a STRRET relative to the parent folder; StrRetToBufW converts it into a bounded UTF-16 buffer and frees STRRET_WSTR storage | A parsing name is requested only for SFGAO_FILESYSTEM entries; resulting paths are ephemeral and must not be persisted/logged |
| WLDE-043 | [CoInitializeEx](https://learn.microsoft.com/en-us/windows/win32/api/combaseapi/nf-combaseapi-coinitializeex), [CoUninitialize](https://learn.microsoft.com/en-us/windows/win32/api/combaseapi/nf-combaseapi-couninitialize), [STA threading model](https://learn.microsoft.com/en-us/windows/win32/com/processes--threads--and-apartments) | A successful STA initialization, including S_FALSE, must be balanced on the same thread; STA work is isolated on a dedicated worker which pumps its message queue between requests | This worker is bounded to one in-flight request. A stuck Shell provider is not forcibly terminated; BGW reports a timeout and does not spawn replacements |

The current inventory is read-only and diagnostic. Its PIDL hash is a
session-scoped opaque key only; it is not a filesystem or durable Shell
identity. BGW keeps native icon presentation unchanged and does not use this
snapshot to enable Groups or suppress native desktop icons.


| WLDE-046 | Repository: rust/library/wl_bgw_runtime/src/desktop_sta.rs, rust/library/wl_bgw_runtime/src/desktop_icon_pipeline.rs, rust/library/wl_bgw_runtime/src/desktop_namespace_worker.rs | Both BGW Shell workers share one message-aware STA wake/event helper, keeping message dispatch consistent between icon acquisition and namespace enumeration | This is an implementation fact verified in the feature branch; it does not make either worker safe to terminate while a Shell provider call is still active |


## WLDE read-only Desktop view milestones — 2026-11-16

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-047 | [MsgWaitForMultipleObjects](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-msgwaitformultipleobjects), [Wait Functions](https://learn.microsoft.com/en-us/windows/win32/sync/wait-functions), [Processes, Threads, and Apartments](https://learn.microsoft.com/en-us/windows/win32/com/processes--threads--and-apartments) | MsgWaitForMultipleObjects can wait on synchronization handles and the calling thread's selected input queue; the return value distinguishes a signaled handle, queued input, timeout and WAIT_FAILED | BGW's shared STA helper waits on its bounded request event with QS_ALLINPUT, then drains the queue. The helper handles WAIT_FAILED and keeps the event handle alive until all waiters/signallers release it; this does not make a blocked Shell call cancellable |
| WLDE-048 | [IFolderView](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ifolderview), [IFolderView::Items](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifolderview-items), [IFolderView::GetItemPosition](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifolderview-getitemposition), [IFolderView::ItemCount](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifolderview-itemcount), [IFolderView::GetCurrentViewMode](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifolderview-getcurrentviewmode) | IFolderView exposes folder-view item enumeration/count, item positions, and view mode; Items returns the interface selected by the caller's requested IID | These method references do not specify how to obtain the correct IFolderView instance for the live Explorer Desktop. Acquisition and per-build behaviour are a separate research milestone. The first adapter remains read-only; do not call selection/position/view-mode setters |

These references define research targets for the next WLDE milestone; they do
not prove that a live Desktop IFolderView acquisition route has been selected
or implemented. Confirm the owning host, COM apartment/lifetime, item/PIDL
scope and coordinate semantics on each supported build before coding against
the interface. Keep all view mutations disabled until the crash-safe journal
and adapter-specific restore proof satisfy plan/architecture/restoration.md.


## WLDE Explorer Desktop IFolderView acquisition — 2026-11-16

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-049 | [IShellWindows](https://learn.microsoft.com/en-us/windows/win32/api/exdisp/nn-exdisp-ishellwindows), [IShellWindows::FindWindowSW](https://learn.microsoft.com/en-us/windows/win32/api/exdisp/nf-exdisp-ishellwindows-findwindowsw), [ShellWindowTypeConstants](https://learn.microsoft.com/en-us/windows/win32/api/exdisp/ne-exdisp-shellwindowtypeconstants), [ShellWindowFindWindowOptions](https://learn.microsoft.com/en-us/windows/win32/api/exdisp/ne-exdisp-shellwindowfindwindowoptions), [Raymond Chen — Manipulating the positions of desktop icons](https://devblogs.microsoft.com/oldnewthing/20130318-00/?p=4933) | The Shell windows collection exposes FindWindowSW; SWC_DESKTOP identifies the Windows Desktop on Vista+; SWFO_NEEDDISPATCH requests an IDispatch. Chen's example uses the Desktop selector and then queries the Desktop browser/view | The API page describes pvarLoc as an absolute PIDL, while the older Chen example passes a CSIDL_DESKTOP VARIANT and the current CorralWindows experiment uses VT_EMPTY. WinLook must test and record the accepted form per target build; do not infer that the two forms are interchangeable |
| WLDE-050 | [IServiceProvider](https://learn.microsoft.com/en-us/windows/win32/api/servprov/nn-servprov-iserviceprovider), [IServiceProvider::QueryService](https://learn.microsoft.com/en-us/windows/win32/api/servprov/nf-servprov-iserviceprovider-queryservice%28refguid_refiid_void%29), [IShellBrowser](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ishellbrowser) | The browser site chain can expose IShellBrowser through QueryService using SID_STopLevelBrowser | Query the service from the IDispatch returned for the SWC_DESKTOP Shell window; do not enumerate unrelated Explorer folder windows |
| WLDE-051 | [IShellBrowser::QueryActiveShellView](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellbrowser-queryactiveshellview), [IShellView](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ishellview), [IFolderView](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ifolderview) | QueryActiveShellView returns the currently active displayed Shell view; IShellView can be queried for IFolderView when that view exposes the interface | QueryActiveShellView is a view-selection method, not proof of Desktop ownership by itself. Keep the SWC_DESKTOP selection and independent host/root validation |
| WLDE-052 | [IFolderView::GetFolder](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifolderview-getfolder), [IPersistFolder2](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ipersistfolder2), [CSIDL](https://learn.microsoft.com/en-us/windows/win32/shell/csidl), [KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid) | GetFolder returns the folder object used by the view (typically IShellFolder); IPersistFolder2::GetCurFolder can expose the folder PIDL; CSIDL_DESKTOP is the virtual Desktop namespace root, unlike the Desktop filesystem directory | IPersistFolder2 availability and the best canonical PIDL comparison must be confirmed against the actual Desktop folder object on each target build; do not treat the FOLDERID_Desktop filesystem path as proof of the virtual root |
| WLDE-053 | [IShellView](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ishellview), [IOleWindow::GetWindow](https://learn.microsoft.com/en-us/windows/win32/api/oleidl/nf-oleidl-iolewindow-getwindow), [GetWindowThreadProcessId](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowthreadprocessid) | IShellView inherits IOleWindow; GetWindow yields a participating native HWND and GetWindowThreadProcessId yields that window's owner PID | Use the view HWND to verify equality with BGW's exact current Explorer PID/process generation and session. The HWND result and ownership still require live validation after view/host recreation |
| WLDE-054 | [IFolderView::Items](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifolderview-items), [IFolderView::ItemCount](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifolderview-itemcount), [IFolderView::GetItemPosition](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifolderview-getitemposition), [_SVGIO](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/ne-shobjidl_core-_svgio) | The view exposes collection enumeration/count and an item's upper-left position in the folder view; SVGIO_ALLVIEW selects the view's full item collection | These calls do not make a multi-call snapshot atomic. The POINT is not documented as an absolute virtual-screen coordinate; validate monitor/DPI mapping before persisting positions |
| WLDE-055 | [CorralWindows README](https://github.com/zoot661/CorralWindows/blob/d548e36f8aa1031098166d2076513cc649d8c51f/README.md), [CorralWindows source](https://github.com/zoot661/CorralWindows/blob/d548e36f8aa1031098166d2076513cc649d8c51f/src/main.cpp), [pinned source commit](https://github.com/zoot661/CorralWindows/commit/d548e36f8aa1031098166d2076513cc649d8c51f) | An independent MIT-licensed read-only experiment demonstrates SWC_DESKTOP → IShellBrowser → IFolderView and reports interactive Windows 10/11 observations | Not a Microsoft contract or WinLook validation. Its README records E_ACCESSDENIED in a restricted execution context and leaves multiple-monitor/DPI scenarios unverified. Inspect/use source under its MIT licence; do not assume its untested cases |


## WLDE Explorer Desktop IFolderView probe — 2026-11-17

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-056 | [IShellWindows](https://learn.microsoft.com/en-us/windows/win32/api/exdisp/nn-exdisp-ishellwindows), [CLSID_ShellWindows / IID_IShellWindows](https://learn.microsoft.com/en-us/windows/desktop/api/exdisp/nn-exdisp-ishellwindows), [IShellWindows::FindWindowSW](https://learn.microsoft.com/en-us/windows/win32/api/exdisp/nf-exdisp-ishellwindows-findwindowsw), [ShellWindowTypeConstants](https://learn.microsoft.com/en-us/windows/win32/api/exdisp/ne-exdisp-shellwindowtypeconstants) | Microsoft documents the Shell Windows collection, its CLSID/IID, and SWC_DESKTOP as the Desktop selector on Vista+ | The public FindWindowSW contract describes pvarLoc as an absolute PIDL. The M0 probe tries the documented/sample forms separately and still validates view-owner and Desktop-root identity |
| WLDE-057 | [Raymond Chen — Desktop IFolderView acquisition sample](https://devblogs.microsoft.com/oldnewthing/20130318-00/?p=4933), [SWFO_NEEDDISPATCH](https://learn.microsoft.com/en-us/windows/win32/api/exdisp/ne-exdisp-shellwindowfindwindowoptions) | The sample uses a CSIDL_DESKTOP VARIANT with SWC_DESKTOP and SWFO_NEEDDISPATCH, then queries IServiceProvider / SID_STopLevelBrowser and gets the active Shell view | Engineering sample is illustrative, not a complete production error-handling or compatibility contract. The probe also tests VT_EMPTY and rejects any result not independently validated |
| WLDE-058 | [IServiceProvider::QueryService](https://learn.microsoft.com/en-us/windows/win32/api/servprov/nf-servprov-iserviceprovider-queryservice%28refguid_refiid_void%29), [IShellBrowser::QueryActiveShellView](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellbrowser-queryactiveshellview), [IShellView](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ishellview) | QueryService with SID_STopLevelBrowser yields the top-level IShellBrowser; QueryActiveShellView supplies the active IShellView; IShellView inherits IOleWindow | The returned view is not trusted until owner-PID and Desktop-root checks pass |
| WLDE-059 | [IFolderView::GetFolder](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifolderview-getfolder), [IPersistFolder2::GetCurFolder](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ipersistfolder2) | GetFolder retrieves the folder object represented by the view; IPersistFolder2 exposes that folder's ITEMIDLIST | The view folder must expose IPersistFolder2 for this initial check; absence is fail-closed pending a separately proven alternative |
| WLDE-060 | [IOleWindow::GetWindow](https://learn.microsoft.com/en-us/windows/win32/api/oleidl/nf-oleidl-iolewindow-getwindow), [GetWindowThreadProcessId](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowthreadprocessid) | The acquired IShellView exposes a participating HWND; GetWindowThreadProcessId returns its thread and process owner | The PID must match BGW's exact current Explorer process identity, including creation-time generation. PID equality alone is not used as a durable identity |
| WLDE-061 | [SHGetFolderLocation](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shgetfolderlocation), [ILIsEqual](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-ilisequal), [CSIDL](https://learn.microsoft.com/en-us/windows/win32/shell/csidl) | SHGetFolderLocation obtains the special-folder PIDL; ILIsEqual performs a binary ITEMIDLIST comparison | A binary mismatch may be a false negative for semantic identity. The probe fails closed instead of accepting a path heuristic or unverified alternate comparison |
| WLDE-062 | [CoInitializeEx](https://learn.microsoft.com/en-us/windows/win32/api/combaseapi/nf-combaseapi-coinitializeex), [CoUninitialize](https://learn.microsoft.com/en-us/windows/win32/api/combaseapi/nf-combaseapi-couninitialize), [COM apartments](https://learn.microsoft.com/en-us/windows/win32/com/processes--threads--and-apartments) | The probe balances its STA initialization, including the S_FALSE nested-initialization case | All COM objects/PIDLs are released on the existing BGW STA worker. No COM pointer or HWND crosses into the BGW host loop |
| WLDE-063 | Repository implementation: \`rust/library/wl_wlde_win32/src/desktop_view.rs\`, \`rust/library/wl_bgw_runtime/src/desktop_namespace_worker.rs\`, \`rust/library/wl_bgw_runtime/src/lib.rs\` | The BGW worker probes IFolderView and enumerates the Desktop namespace on one bounded, message-aware STA request; the view result is a path-free DTO | Source presence and successful compilation do not prove the acquisition works on a live OS build. Interactive Windows VM/device validation remains mandatory |


| WLDE-064 | [Microsoft VARIANT structure](https://learn.microsoft.com/en-us/windows/win32/winauto/variant-structure), [Microsoft VARENUM](https://learn.microsoft.com/en-us/windows/win32/api/wtypes/ne-wtypes-varenum), [Windows SDK wtypes.h](https://github.com/tpn/winsdk-10/blob/master/Include/10.0.16299.0/shared/wtypes.h), [Rust windows crate VARIANT bindings](https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/System/Variant/struct.VARIANT.html) | VARIANT's union is architecture-sensitive; the BRECORD arm contains two pointers. The manually represented ABI therefore reserves two pointer-sized words in the union, yielding 24 bytes on x64 and 16 bytes on x86 | The probe uses only VT_EMPTY and VT_I4, but the passed VARIANT storage must still satisfy the full native ABI size/alignment. Architecture-specific size assertions guard the manual FFI layout |


| WLDE-065 | [Windows SDK ExDisp.Idl — IShellWindows](https://github.com/tpn/winsdk-10/blob/master/Include/10.0.14393.0/um/ExDisp.Idl), [Windows SDK ShObjIdl.idl — IShellBrowser, IFolderView, IPersistFolder2](https://github.com/tpn/winsdk-10/blob/master/Include/10.0.14393.0/um/ShObjIdl.idl), [Microsoft Node.js Tools — SystemUtilities.cs](https://github.com/microsoft/nodejstools/blob/main/Nodejs/Product/Nodejs/SharedProject/SystemUtilities.cs) | The SDK IDL declares IShellWindows' method order after IDispatch, placing FindWindowSW at absolute vtable slot 15. IShellBrowser derives from IOleWindow; its method order places QueryActiveShellView at absolute slot 15. IFolderView method order places GetFolder at slot 5, and IPersistFolder2 inherits IPersistFolder/IPersist and places GetCurFolder at slot 5. Microsoft Node.js Tools independently declares the twelve IShellBrowser vtable gaps then QueryActiveShellView | This evidence is for the raw COM vtable slots used by the hand-written binding. Keep explicit slot constants and regression tests beside the binding; do not change slots based on guessed method indexes |


## WLDE external wallpaper and skin integrations — 2026-11-17

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-066 | [Lively Command Line Controls](https://github.com/rocksdanister/lively/wiki/Command-Line-Controls), [Lively command utility usage](https://github.com/rocksdanister/lively/wiki/Command-Line-Controls/32b0c9e76105f57a27e9c73a811be61860930435) | Lively documents setwp with a file path and optional monitor, closewp, playback/volume controls and a separate livelycu command utility; its main app should already be running for command dispatch | The public CLI is the supported hand-off. Private named-pipe gRPC is not part of WinLook's contract. Main executable names differ across Lively releases; the user selects the installed executable |
| WLDE-067 | [Lively FileTypes.cs](https://github.com/lively-community/lively/blob/25a0a5f4ed1988ff42117d3a17feb321062237fe/src/Lively/Lively.Common/FileTypes.cs), [WallpaperType.cs](https://github.com/lively-community/lively/blob/25a0a5f4ed1988ff42117d3a17feb321062237fe/src/Lively/Lively.Models/Enums/WallpaperType.cs) | Current Lively source registers video, picture, GIF, HTML/web and executable/game wallpaper classes | The initial WinLook adapter intentionally accepts ordinary media, HTML and Lively project folders only; executable wallpapers are excluded to avoid arbitrary application launch |
| WLDE-068 | [Lively WallpaperPluginFactory.cs](https://github.com/lively-community/lively/blob/25a0a5f4ed1988ff42117d3a17feb321062237fe/src/Lively/Lively/Factories/WallpaperPluginFactory.cs), [Lively repository](https://github.com/lively-community/lively/tree/25a0a5f4ed1988ff42117d3a17feb321062237fe) | Lively separates its Core/UI and selects distinct playback backends/plugins for content type and configuration, including WebView2/Cef and native media players | Used as an architecture reference for a future WLDE decoder/player backend interface; WinLook does not copy or embed Lively player source |
| WLDE-069 | [Rainmeter bangs](https://docs.rainmeter.net/manual/bangs/) | Rainmeter accepts documented bangs on the Rainmeter.exe command line, including !ActivateConfig, !DeactivateConfig, !Refresh and !RefreshApp; a config argument must be supplied when required by a command-line bang | WinLook exposes only these typed operations. Arbitrary bang execution and unvalidated config strings are not exposed |
| WLDE-070 | [Installing Rainmeter Skins](https://docs.rainmeter.net/manual/installing-skins/) | .rmskin packages are installed through the Rainmeter Skin Installer and user confirmation; portable installs can launch SkinInstaller.exe and browse to the package. Packages may include native plugin DLLs | WinLook validates the selected file extension but does not unpack/install it; the user completes installation in Rainmeter's official UI. Plugin DLLs are never loaded into BGW |
| WLDE-071 | [Rainmeter Developers](https://docs.rainmeter.net/developers/), [Rainmeter MeasurePlugin.cpp](https://github.com/rainmeter/rainmeter/blob/96ec0b343e1c576580ca9d2d3eac7f13503bce3c/Library/MeasurePlugin.cpp), [Rainmeter MeasurePlugin.h](https://github.com/rainmeter/rainmeter/blob/96ec0b343e1c576580ca9d2d3eac7f13503bce3c/Library/MeasurePlugin.h) | Rainmeter documents C++/C# plugins; its implementation loads plugin exports and calls lifecycle/update/string/bang callbacks in the Rainmeter host | A Rainmeter plugin is native executable code, not a passive skin asset. WinLook does not load arbitrary Rainmeter DLLs in BGW or its own address space |
| WLDE-072 | [Lively GPL-3 license](https://github.com/lively-community/lively/blob/25a0a5f4ed1988ff42117d3a17feb321062237fe/LICENSE), [Rainmeter GPL-2 license](https://github.com/rainmeter/rainmeter/blob/96ec0b343e1c576580ca9d2d3eac7f13503bce3/LICENSE) | The inspected Lively source is GPL-3 and the inspected Rainmeter source is GPL-2 | The WinLook adapters use documented external command interfaces and do not copy/bundle these sources. Any future source/binary redistribution needs a separate licence review |
| WLDE-073 | [Rainmeter Version History](https://docs.rainmeter.net/history/), [Rainmeter 5.0 Changes](https://www.rainmeter.net/changes-5.0/) | The version history states 4.5.27 (October 6, 2026) is the last version for older Windows/32-bit systems, and Rainmeter 5.0 requires 64-bit Windows 10 version 1903+ or Windows 11 | The current Rainmeter homepage labels the 4.5.28 download for Windows 7 or later, so public summary wording is inconsistent around the 4.5.28 support boundary. Do not hard-code an OS/architecture cutoff until the actual installer and target builds are verified |

These upstream references are implementation research, not a blanket claim of
compatibility. The first integrations remain user-selected, out-of-process
command hand-offs. No third-party runtime source or plugin DLL is copied into
WinLook.


## WLDE external integration follow-up — 2026-11-17

| ID | Source | Claim supported | Scope / caveat |
|---|---|---|---|
| WLDE-074 | [Rainmeter 4.5.28 release](https://github.com/rainmeter/rainmeter/releases/tag/v4.5.28.3936), [Rainmeter 5.0.0 RC2 release](https://github.com/rainmeter/rainmeter/releases/tag/v5.0.0.5363), [Rainmeter home page](https://www.rainmeter.net/), [Rainmeter 5.0 changes](https://www.rainmeter.net/changes-5.0/) | The release API lists 4.5.28 (October 12, 2026) as latest stable 4.5 and 5.0.0 RC2 (November 16, 2026) as prerelease. The 5.0 change notes require 64-bit Windows 10 1903+ or Windows 11. The current homepage labels 4.5.28 download as Windows 7 or later | The history page's 4.5.27 legacy/32-bit statement and current homepage's 4.5.28 OS label are not enough to infer a definitive 4.5.28 architecture/OS matrix; verify actual installers and supported targets before adding automatic compatibility gates |
| WLDE-075 | [Lively Command Line Controls](https://github.com/lively-community/lively/wiki/Command-Line-Controls), pinned [Lively command argument model](https://github.com/lively-community/lively/blob/25a0a5f4ed1988ff42117d3a17feb321062237fe/src/Lively/Lively.Common/CommandlineArgs.cs) | Lively documents seekwp --value with an optional monitor, relative values using +/- prefixes, and setprop --monitor with key=value syntax | WLDE adds typed bounded seek values and optional monitor-scoped properties; screenshot and other utility commands remain follow-up work. Do not expose arbitrary Lively command strings |


| WLDE-076 | [Rainmeter Bangs — Command Line Arguments and Skin bangs](https://docs.rainmeter.net/manual/bangs/) | Rainmeter allows bangs from the command line. The Config argument is mandatory from the command line even where it is optional inside a skin; documented skin controls include !Show, !Hide, !Toggle and !Move X,Y | WLDE exposes typed visibility actions for an explicit loaded config and numeric integer coordinates only; it does not pass arbitrary bang strings, formulas or variables |

| WLDE-077 | [Lively Wallpaper — Command Line Controls](https://github.com/lively-community/lively/wiki/Command-Line-Controls) | The current Lively command reference says commands can be sent through the main executable or the separate command utility; it documents the `app --play` / `app --volume` family alongside `setwp`, `closewp`, `seekwp` and `setprop` | The WLDE adapter exposes a typed subset only. This does not prove an installed-version matrix, command acknowledgement or runtime presentation state |

## Traton — Windows target identity and native event boundary (2026-11-19)

| ID | Source | Claim supported | Scope / consequence |
|---|---|---|---|
| TRATON-001 | [IsWow64Process2](https://learn.microsoft.com/en-us/windows/win32/api/wow64apiset/nf-wow64apiset-iswow64process2) and [windows-sys 0.61.2 binding](https://docs.rs/windows-sys/0.61.2/windows_sys/Win32/System/Threading/fn.IsWow64Process2.html) | Reports the emulated process machine and native machine; UNKNOWN process-machine means the process is native. Minimum supported client is Windows 10 version 1709 | Traton's native target probe is gated below build 16299; the fixed first compatibility reference remains Windows 10 22H2/build 19045. Process and native architecture remain distinct |
| TRATON-002 | [RegOpenKeyExW](https://learn.microsoft.com/en-us/windows/win32/api/winreg/nf-winreg-regopenkeyexw), [RegQueryValueExW](https://learn.microsoft.com/en-us/windows/win32/api/winreg/nf-winreg-regqueryvalueexw), [registry key security/access rights](https://learn.microsoft.com/en-us/windows/win32/sysinfo/registry-key-security-and-access-rights), [alternate registry view](https://learn.microsoft.com/en-us/windows/win32/winprog64/accessing-an-alternate-registry-view) | Registry reads can be restricted to KEY_QUERY_VALUE; KEY_WOW64_64KEY selects the 64-bit view and is ignored on 32-bit Windows | The target probe reads CurrentBuildNumber/CurrentBuild, UBR, DisplayVersion/ReleaseId, ProductName, EditionID and InstallationType. It does not write registry values or expand REG_EXPAND_SZ data |
| TRATON-003 | [GetCurrentProcessId](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getcurrentprocessid) and [ProcessIdToSessionId](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-processidtosessionid) | Identifies the current process and its Remote Desktop Services session | Session is part of the runtime target identity. PID is ephemeral and is not a persistent object/profile ID |
| TRATON-004 | [SetWinEventHook](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook), [UnhookWinEvent](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-unhookwinevent) | The installing thread must run a message loop; out-of-context callbacks run on that thread and may be re-entered; the hook must be removed on the installing thread | BGW uses a dedicated message-pump thread, atomic-only callback, same-thread unhook and shared auto-reset wake. Selected categories cover the current desktop while BGW's own process is skipped; Traton normalizes event IDs, and the HWND-backed object filter does not imply root/top-level identity |

| TRATON-005 | [CreateEventW](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-createeventw), [SetEvent](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-setevent), [WaitForMultipleObjects](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitformultipleobjects), [WaitForSingleObject](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitforsingleobject) | Kernel event objects support auto-reset signaling; a wait can select whichever of multiple handles becomes signaled or return on timeout | BGW shares one auto-reset event between the WinEvent pump and host loop. The folder watcher waits on User/Public Desktop notification handles plus this event; if no folder watcher is available BGW waits directly on the same signal. Shared ownership closes the native handle only after all clones are dropped |

The v9 research catalogue's Tactics 32 and 151 are candidate inspiration for
out-of-context WinEvent observation, not proof that every event is supported on
every target.

## WLDE Plan B — WinLook-owned ExplorerBrowser view hosting — 2026-11-19

| ID | Source | Claim supported | Scope / consequence |
|---|---|---|---|
| WLDE-040 | [IExplorerBrowser interface](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-iexplorerbrowser) | The Shell provides CLSID_ExplorerBrowser; the object can host a Shell view and exposes GetCurrentView to retrieve the current view interface | Documented hosted-view API, minimum Windows Vista desktop apps. This creates a view within the supplied app window; it is not proof of desktop replacement or parity with Explorer's live desktop |
| WLDE-041 | [IExplorerBrowser::Initialize](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-iexplorerbrowser-initialize) | Initializes the browser with a parent HWND, parent-client RECT and FOLDERSETTINGS; after successful initialization the caller must call Destroy to release windowed resources | WinLook creates and owns the parent HWND and must create/use/destroy the control on the owning STA thread |
| WLDE-042 | [IExplorerBrowser::BrowseToIDList](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-iexplorerbrowser-browsetoidlist) | SBSP_ABSOLUTE identifies an absolute PIDL relative to the Desktop | Used only to navigate the app-owned control to the virtual Desktop root; PIDLs remain temporary adapter-local values |
| WLDE-043 | [IExplorerBrowser::GetCurrentView](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-iexplorerbrowser-getcurrentview) | Returns the requested interface for the current browser view; IFolderView is one documented typical interface | The adapter reacquires the view on each snapshot and keeps returned COM interfaces local to the STA |
| WLDE-044 | [IFolderView::ItemCount](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifolderview-itemcount), [IFolderView::Items](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifolderview-items), [IFolderView::GetItemPosition](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifolderview-getitemposition) | ItemCount reports the view's displayed item count; Items provides an enumerator; GetItemPosition returns an item's upper-left point in the folder view | Count/Items are read-only snapshot inputs. Position is view-relative; it is not a virtual-screen or monitor coordinate. Ordinal is transient and cannot be used as persistent item identity |


## Traton — read-only Windows 10 22H2 taskbar window discovery (2026-11-19)

| ID | Source | Claim supported | Scope / consequence |
|---|---|---|---|
| TRATON-006 | [FindWindowW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-findwindoww), [FindWindowExW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-findwindowexw) | Locates top-level windows by class/title and enumerates matching windows | Traton uses `Shell_TrayWnd` and `Shell_SecondaryTrayWnd` only in an explicitly build-scoped Windows 10 22H2 adapter; these class names are Shell implementation details, not a documented taskbar object model |
| TRATON-007 | [GetWindowThreadProcessId](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowthreadprocessid), [GetWindowRect](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowrect), [IsWindowVisible](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-iswindowvisible) | Gets window owner PID, screen-space bounding rectangle, and WS_VISIBLE style state; GetWindowRect is DPI-virtualized and can include invisible resize borders; IsWindowVisible does not prove unobscured visibility | Every taskbar HWND is checked against BGW's already-verified Explorer PID and discarded after snapshot. The API returns only role/bounds/style state, not item identities or visibility guarantees for taskbar buttons |

The Traton provider is read-only and exact-build scoped to 19045. It does not
move, hide, subclass or otherwise mutate Explorer. The underlying class names
are a compatibility observation, not a promise that the same names or
semantics are supported on Windows 11 or later cumulative updates.
