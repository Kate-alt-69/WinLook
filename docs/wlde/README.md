# WLDE — WinLook Desktop Engine (WALDE)

WLDE is the integrated subsystem for wallpapers, widgets, desktop presentation,
the local wallpaper library and community catalogue. It is not a separate
Wallpaper Engine product and it does not replace Explorer or DWM.

For reusable components, package relationships, Rust/C89 integration examples,
public API maps and verification commands, start with the
[WinLook shared library catalog](../../rust/library/README.md).

## Current implementation

The new portable core is split into paired language libraries:

- Rust: [wl_wlde](../../rust/library/wl_wlde/README.md)
- C89: [wl_Lwlde](../../C/library/wl_Lwlde/README.md)

Both currently implement bounded monitor topology and placement math, a single
scene clock built on the existing animation libraries, visibility-aware frame
scheduling, Normal/Optimize/Suspend policies and explicit presentation
capability gates. CPUv/GPUv remain the resource admission/accounting layer.

The C core uses caller-supplied monitor storage (up to 16 records), does not
allocate during placement or scene ticks, and keeps non-owning pointers to
already-initialized CPUv/GPUv governors. The Rust core validates topology
replacement before applying it and owns its CPUv/GPUv governor instances.
Neither API creates timers or worker threads.

Both cores now also expose a matching caller-fed resource-pressure controller.
The host supplies independent CPU, GPU, RAM and VRAM percentage samples; a
configurable maximum-domain policy with consecutive enter/recovery windows
produces Normal, Optimize or Suspend. This policy is separate from CPUv/GPUv's
per-work admission tickets and does not collect operating system telemetry.
Optimize lowers playback to 30 FPS; Suspend stops animation frame requests.
The sampling backend and cadence remain host work.

Both cores now also expose a matching Game Mode resolver. It uses a bounded
set of per-application SHA-256 fingerprints supplied by the host, with exact
user profiles taking precedence over optional OS Game Mode and fullscreen
fallbacks. Non-foreground applications resolve to Normal. The resolver does
not enumerate processes, hash executable files or collect Windows signals;
platform detection and profile persistence remain open.

The Rust and C89 cores now also have a bounded desktop presentation model:
Groups hold references to application shortcuts, files and folders without
creating filesystem directories or moving original Shell items. The Rust API
adds a type-aware right-click action contract and Android-style adaptive app-icon metadata/composition
with separate foreground/background asset references, optional monochrome
artwork, shape masks and safe-zone scaling. The C89 API validates the same
Group and adaptive-icon data and exposes the matching context-action query.

The modern Rust side now also has a separate
[Win32 monitor adapter](../../rust/library/wl_wlde_win32/README.md). It builds
bounded snapshots from attached GDI display devices and exposes a transactional
refresh API plus a predicate for display/device-change messages. Windows 10
and Windows 11 backend modules re-export the same functions. The adapter does
not install a message hook or poll: the host must call it from its own event
loop. C89 remains the portable policy/scene core and receives monitor snapshots
from its platform host.


The modern `wl_wlde_win32` adapter now exposes `discover_desktop_host()`.
It resolves `GetShellWindow()` to its owning PID, verifies the process image
is `explorer.exe`, checks the process is in the same interactive session
as BGW, and records its creation time so PID reuse after Explorer restart is
detectable. `is_same_desktop_host()` re-probes before a bridge reattachment.
This is host discovery only; it does not inject a DLL or install a Shell hook.
Because the probe uses `ProcessIdToSessionId` and
`QueryFullProcessImageNameW`, that modern Rust implementation is Vista+;
pre-Vista systems need a separate classic adapter.

The independent `winlook-bgw` package now hosts the first runtime monitor.
It holds a query/synchronization-only Explorer process handle, waits rather
than polling continuously, checks the current Shell desktop owner every five
seconds, and rediscovers after Explorer exit or host replacement. It emits
status through `OutputDebugStringW`; this is not persistent logging. BGW
startup registration, authenticated Manager IPC, configuration persistence,
Shell extension/hook installation, icon suppression/restoration, Group
presentation and wallpaper rendering remain unimplemented.

## Read-only Shell namespace inventory

The modern Win32 adapter and BGW runtime now perform a bounded read-only
enumeration of direct children exposed by the root Desktop IShellFolder. This
supplements the filesystem-only User/Public Desktop inventory with virtual
namespace records and filesystem-backed Shell items. BGW performs the calls on
one isolated STA worker using the shared BGW message-aware STA helper and
reports aggregate counts without logging item names or paths.

PIDL-derived IDs are session-only and are not written into Group/layout
persistence. The snapshot is not the actual IFolderView desktop view: item
visibility/filtering, positions, order, selection, and view state remain
unimplemented. Native icon replacement, Shell hooks, Group presentation and
crash-safe restoration remain disabled.

## Manager UI coverage

The shared Manager navigation now includes a dedicated destination for each
WLDE module: Wallpaper, Wallpaper Store, Wallpaper Engine, Free Catalogues,
Wallpaper Library, Widgets, Resource & Performance, Desktop Groups, Rainmeter,
Game Mode and Displays. The UI uses the WinLook Graphite dark design system,
with bordered status cards and explicit readiness labels rather than empty
white pages.

The Windows 10 Win32 Manager reports a real monitor snapshot at startup and
refreshes it on `WM_DISPLAYCHANGE` and
`WM_DEVICECHANGE/DBT_DEVNODES_CHANGED`, with a manual refresh action as well.
The Windows 11 Manager also reports a real snapshot and offers manual refresh;
wiring display/device notifications into its Windows Reactor event loop remains
open. Neither shell claims DPI/orientation/session reconciliation yet.

The UI reports the current boundary honestly: the Store provider actions and
Wallpaper Engine hand-off are available; the monitor snapshot, resource
policy, Game Mode resolver, virtual Group model and adaptive app-icon bitmap compositor exist.
Windows telemetry, foreground/fullscreen detection, profile persistence, local
library import, native wallpaper rendering, live desktop-view membership,
icon replacement/drawing into the desktop, custom right-click presentation, widget execution and
Rainmeter runtime are not connected. Desktop Groups remain visibly disabled
until crash-safe Shell restoration is proven.

## Renderer boundary

**This is not yet a usable desktop wallpaper renderer.** The current branch
can enumerate attached Windows monitors through the separate Win32 adapter.
The Windows 10 Manager refreshes snapshots on display/device notifications;
the Windows 11 Manager currently refreshes manually, and the WLDE runtime does
not yet own a complete cross-session/DPI-aware monitor lifecycle. It does not create desktop-owned surfaces, draw pixels, decode
image/video assets, host widgets, parse wallpaper packages, provide in-app
catalogue search/downloads, run Rainmeter skins or manage desktop icons. The
Store provider directory and Wallpaper Engine hand-off remain separate from
the native WLDE renderer.

On Windows 8 and later, the documented IDesktopWallpaper interface sets and
queries static wallpaper paths by monitor. It does not expose an animated
frame-surface API. Windows.UI.Composition supplies application visual-layer
primitives, but that alone is not a documented way to install an animated
surface behind Explorer's desktop icons. See Microsoft's
[SetWallpaper API](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-idesktopwallpaper-setwallpaper),
[IDesktopWallpaper interface](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-idesktopwallpaper)
and [visual-layer documentation](https://learn.microsoft.com/en-us/windows/apps/develop/ui/visual-layer/).

Do not substitute undocumented WorkerW/Progman parent-window assumptions,
modify Explorer.exe, disable DWM or move real desktop shortcuts. Any future
presentation adapter must report its actual capabilities and restore the
native desktop after failure, shutdown and uninstall.


## Required Explorer Desktop Bridge

The Explorer Desktop Bridge is a required BGW/WLDE runtime component on every
supported Windows session where Explorer owns the desktop. It is not a
per-feature opt-in and is not limited to Windows 10/11. BGW identifies the
actual desktop-owning Shell process for the current session and selects a
generation-specific adapter. Windows 95/98/Me/NT/2000/XP, Vista, 7, 8, 8.1,
10 and 11 need separate capability evidence; API presence on one generation
does not prove equivalent desktop behaviour on another.

The bridge connects Explorer desktop item discovery, identity, icon
presentation and context-menu events to the out-of-process WLDE host. Short,
bounded Shell callbacks stay in-process; wallpaper rendering, media decoding,
Group persistence, network work and other expensive operations stay in BGW.
WLDE owns the custom desktop presentation while Windows Shell retains
filesystem operations, item activation, permissions and native file semantics.
DWM remains the compositor; WinLook is not replacing DWM.

Use supported Shell COM/extension interfaces first where they provide the
required event/command/icon contract. For desktop-specific interception or
presentation that those interfaces do not expose, the platform adapter may
use a narrowly scoped in-process runtime hook in the actual Explorer desktop
process. This hook is part of the mandatory adapter, not a user-facing opt-in.
It must be isolated by OS build/architecture, monitored by BGW, and backed by
a rollback/recovery path. Do not patch Explorer.exe on disk or attach to
unrelated Explorer folder-window processes.

If the adapter cannot prove compatibility or restoration, it must fail closed:
leave native desktop items visible, disable only the unavailable WLDE desktop
presentation capability, and report the exact limitation. BGW must detect
Explorer restart/crash, re-establish the bridge safely and reconcile the
last-known desktop inventory without deleting or recreating user items.

## Integrated Wallpaper Store provider hub

The Store lives inside the WinLook Manager navigation:

Wallpaper → Wallpaper Store → Wallpaper Engine / Free Catalogues

The shared Manager model exposes nested navigation labels, and both the
Windows 10 Win32 shell and Windows 11 WinUI shell provide the provider actions.

### Wallpaper Engine

- **Browse for Wallpaper Engine** opens the native file picker filtered to
  wallpaper64.exe / wallpaper32.exe. Startup discovery first checks common
  Steam locations and the Steam libraryfolders.vdf entries.
- **Browse Wallpaper** opens the detected Steam Workshop content directory
  (steamapps/workshop/content/431960) as its initial folder, while still
  allowing another local path to be chosen.
- A selected project.json, index.html, .pkg, or supported media file is
  validated as a local file, then handed to the selected Wallpaper Engine
  executable using its documented -control openWallpaper -file arguments.
  Wallpaper Engine must already be running.
- Steam remains responsible for user authentication, subscriptions,
  purchases, downloads and updates. WinLook does not change Steam's files,
  unpack proprietary packages or redistribute Workshop content.

### Free/open providers

The initial directory lists Openverse, Wikimedia Commons and NASA Image and
Video Library. The Manager opens their official catalogue pages in the default
browser. Provider-level Free status is not a license grant for every item:
Openverse metadata/license information must be checked against the source;
Commons terms are attached to each file page; NASA media can contain credited
third-party works that remain copyrighted.

### Boundary of this implementation

The Rust wl_wlde and C89 wl_Lwlde cores expose matching immutable
provider metadata. The Rust provider bridge also discovers a local Wallpaper
Engine install, validates local targets and sends the official command line.
This does not yet implement a WinLook-hosted Store search API, embedded
provider browser, item previews/details, direct download, resumable transfers,
attribution sidecars, package signing/moderation or creator publishing. The
existing renderer/media and desktop-surface acceptance gates remain open.

## Runtime policy

- Visibility Unknown and partially contributing regions are treated as visible.
  Only known full occlusion suppresses animation frame requests.
- One frame clock is shared across the full scene. Normal uses 60 FPS;
  Optimize and Power Saver use 30 FPS; Suspend, static-only and full-occlusion
  states request no animation frames. Game Mode profile resolution feeds this
  existing Normal/Optimize/Suspend policy. Resume discards hidden elapsed time.
- Automatic pressure handling preserves source image/video fidelity. It defers
  nonessential work, pauses decode/animation, holds a last-known-good frame,
  releases recoverable resources and suspends when required. It does not
  silently downsample or re-encode user assets.
- CPUv/GPUv estimates and tickets are caller-provided accounting/admission
  values. They are not system CPU/GPU telemetry and do not schedule unrelated
  processes. The separate resource-pressure policy accepts host-supplied
  system-domain percentages but does not sample them itself.
- Interactive content requires an isolated runtime and explicit capabilities.
  The current cores do not execute scripts.
- Desktop Groups remain unavailable unless the adapter proves both virtual
  presentation and crash-safe restoration of original Shell items.
- Adaptive app icons can be composed from caller-decoded RGBA layers by the
  Rust and C89 cores; live Shell extraction, icon registration and desktop-tile
  presentation remain adapter work.

## Next implementation gates

1. Wire the Windows 11 host event loop to display/device notifications, then
   test both modern shells for DPI changes, docking and remote sessions.
2. Add trusted Win10/11 telemetry providers and sampling cadence for the
   resource controller; test transitions under independent CPU/GPU/RAM/VRAM
   pressure.
3. Implement a documented static-wallpaper fallback and record/restore the
   user's original wallpaper state.
4. Resolve and test an animated desktop surface that preserves Explorer/DWM
   ownership; do not ship undocumented parenting as a supported contract.
5. Add bounded image/video decoding, GPU allocation/submission, device-loss
   recovery and visibility/power/session integration.
6. Add signed/hash-verified .wl.wp/.wl.i.wp import, local library and offline
   catalogue metadata.
7. Add restricted widget/interactive hosting and a reviewed Rainmeter subset.
8. Keep Groups disabled until crash-safe restore is demonstrated on each OS.
9. Add real Windows 10/11 visual, multi-monitor, lock/unlock, remote-session,
   fullscreen/game, low-end hardware and uninstall restoration testing.

Run the shared Rust/C gate with:

    python build.py verify libraries --sanitizers

A green portable library gate verifies only these shared contracts; it does not
prove Windows desktop presentation or overall WLDE acceptance.


### Reusable app-icon output buffers

BGW should use Rust's `render_adaptive_app_icon_into()` with a reusable
caller-owned RGBA buffer. The allocating `render_adaptive_app_icon()` helper
is retained for convenience and delegates to the same compositor. The C89 API
already accepts caller-owned output storage. Both compositors leave source
buffers unchanged and must run outside time-sensitive Explorer callbacks.


## Normalized desktop layout contract

The Rust and C89 WLDE cores now expose the same bounded placement model.
Ungrouped desktop items and Group tiles each receive exactly one top-level
placement; Group members cannot also be rendered as separate top-level icons.
A placement stores the current monitor ID, x/y anchors in 0–10,000 basis
points relative to that monitor's work area, and a z-order hint. Replacing the
layout validates the full inventory, Groups and monitor topology before
committing, so stale items, duplicate entries, missing placements, unknown
monitors and invalid coordinates do not replace the last valid model.

The layout is data only. It does not move files, create folders, alter
shortcuts, draw or suppress native icons, create Group tiles or intercept
Explorer menus. BGW now loads a versioned machine-local Groups/layout snapshot
through `wl_bgw_runtime::DesktopStateStore`, validating it against the live
inventory and monitor topology. The store is configuration persistence, not a
restoration journal; stale references and monitor mappings are rejected rather
than guessed. Manager-driven saves still require authenticated BGW IPC, and
live desktop presentation remains disabled until the native Explorer bridge
and crash-safe icon restoration are tested.


The current change watcher is a modern Win10/11 adapter. Its API contract
starts at Windows XP; it is not reused blindly by the planned Windows 95–2000
C targets. It waits on non-recursive User/Public Desktop change handles,
re-arms a signaled handle and re-enumerates the entire bounded snapshot. It
watches only file/directory-name changes, not ordinary content writes.
Remote/UNC paths retain a five-second fallback because notification delivery
is not guaranteed there.


## Desktop item identity and future Group persistence

The modern Win32 inventory prefers the volume serial plus 128-bit
`FILE_ID_128` returned by `GetFileInformationByHandleEx(FileIdInfo)`, with
creation FILETIME as an additional discriminator. Each item exposes whether
its key is `FilesystemFileId` or `PathFallback`. Unique single-link IDs
preserve Group references across ordinary same-volume NTFS renames. The
adapter deliberately avoids the legacy 64-bit index because Microsoft does
not guarantee its uniqueness on ReFS. A zero/unsupported 128-bit ID,
unavailable creation timestamp, hard-link ambiguity or duplicate identity
uses a path-hash fallback rather than collapsing separate desktop entries.

This is not a permanent identity guarantee across deletion/re-creation.
File IDs can be reused and network filesystems may return partial information.
The BGW-owned local Group/layout store persists the identity kind and rejects
stale fallback references without rewriting the saved state. It is
configuration persistence, not the crash-safe native icon/Shell restoration
journal; Group presentation remains disabled until that separate recovery
path is implemented and tested.


## Read-only Shell icon extraction

The modern Win32 adapter can now request the Shell icon for a filesystem-backed
Desktop inventory record through `extract_desktop_shell_icon()`. The result
owns its HICON and reports native dimensions; dropping it releases the icon,
and temporary HBITMAPs from `GetIconInfo` are released immediately. Callers
must perform this Shell operation on a BGW worker because Shell icon handlers
can perform blocking work. The path-based `SHGetFileInfoW` boundary enforces
its documented MAX_PATH input limit; inventory can still contain longer
paths, but their icon extraction returns a typed `PathTooLong` error.

This does not change Explorer's native icon presentation. The new
`rasterize_desktop_shell_icon_rgba()` returns bounded 512×512 straight-alpha
RGBA suitable for the existing adaptive icon compositor. It reconstructs
source coverage from black/white backdrop renders, supports normal alpha and
classic AND/XOR icons where representable, and rejects screen-dependent
inversion pixels rather than guessing. It flushes GDI before reading the
directly accessible DIB pixels and restores the selected object before
releasing the DIB. BGW now provides a bounded DPI/theme/identity-aware
memory cache and a zero-copy borrowed AdaptiveIconImageView handoff; live
presentation remains outstanding. The operation covers filesystem Desktop paths only; virtual
namespace items and exact Explorer view membership require the later Shell-view
bridge. The BGW/native restore boundary remains unchanged.


## Memory-only BGW Shell icon pipeline

BGW now queues read-only Shell icon work to one dedicated worker. It
initializes COM before calling SHGetFileInfoW, extracts an owned HICON,
and rasterizes it into bounded straight-alpha RGBA. The BGW host-monitor loop
only submits requests and polls results. Work/result queues hold at most 16
entries each, and an LRU cache is capped at 256 images / 8 MiB.

Cache keys contain opaque item identity, identity kind, icon size, DPI and
theme generation. A new Explorer host drops the previous cache generation.
On inventory refresh, stale results are discarded and path-fallback artwork
is reacquired; still-present filesystem-ID artwork can be retained. The cache
is memory-only and writes no paths or artwork to the persisted Group/layout
state.

This is artwork acquisition only. It does not hide native Explorer icons,
replace Shell registrations, draw Group tiles or turn on presentation. The
separate crash-safe restoration journal remains mandatory. Microsoft COM
requirements are in WLDE-035 of plan/references/SOURCES.md.


## M0–M3: live Explorer Desktop view acquisition, snapshot, and durable journal

The Win32 adapter contains read-only probe and snapshot paths for the live
Desktop view (`probe_desktop_folder_view` for M0 and `snapshot_desktop_folder_view`
for M1). It asks the registered Shell Windows collection for `SWC_DESKTOP`,
resolves the active `IShellView` and requires `IFolderView`, validates the view
HWND against BGW's exact Explorer process generation and virtual Desktop root
PIDL, and captures a bounded (4,096-item) view-mode and view-relative item
position snapshot without mutating Explorer state.

BGW's bounded STA `DesktopViewWorker` runs that snapshot alongside the
separate root namespace inventory and tracks `view_generation` changes (M2).
BGW also opens and verifies the single-writer durable restoration journal
(`wl_bgw_runtime::DesktopRestoreJournalStore`, M3) with exclusive file sharing,
`FlushFileBuffers` (`sync_all`) transaction boundaries, torn-tail recovery, and
fail-closed corruption handling. It does not change Explorer presentation or pass
COM pointers, HWNDs, PIDLs, item names or paths into persistent state.

**Remaining gates:** interactive Windows validation of M0/M1 across the
supported build/UBR and mixed-DPI/multi-monitor matrix, M4 per-build adapter
ownership proofs, and M6 end-to-end crash/fault-injection on Windows still gate
M5 native icon suppression and Group presentation.

