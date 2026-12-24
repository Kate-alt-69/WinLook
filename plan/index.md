# WinLook Workspace Index

Read this index first when resuming work, then open only the relevant sections/files.

## Authoritative documents
- Repository landing page: [README.md](../README.md)
- Living project plan: [Plan.md](Plan.md)
- Detailed dependency-ordered roadmap: [roadmap.md](roadmap.md)
- Compatibility methodology: [compatibility/README.md](compatibility/README.md)
- Compatibility matrix: [compatibility/matrix.md](compatibility/matrix.md)
- Per-version pages: [win95](compatibility/win95.md), [win98](compatibility/win98.md), [winme](compatibility/winme.md), [nt4](compatibility/nt4.md), [win2000](compatibility/win2000.md), [winxp](compatibility/winxp.md), [vista](compatibility/vista.md), [win7](compatibility/win7.md), [win8](compatibility/win8.md), [win81](compatibility/win81.md), [win10](compatibility/win10.md), [win11](compatibility/win11.md)
- Architecture overview: [architecture/overview.md](architecture/overview.md)
- Two-executable BGW runtime: [architecture/background-runtime.md](architecture/background-runtime.md)
- User-defined repository layout: [architecture/repository-layout.md](architecture/repository-layout.md)
- Manager UI architecture: [architecture/ui-architecture.md](architecture/ui-architecture.md)
- Public Rust UI foundation and styling API: [../docs/wl_ui/README.md](../docs/wl_ui/README.md)
- Rust design tokens, selectors and CSS output: [../docs/wl_ui/styling.md](../docs/wl_ui/styling.md)
- Shared Rust/C animation runtime and host frame clock: [../docs/wl_ui/animation.md](../docs/wl_ui/animation.md)
- WLDE portable scene core and platform-renderer gates: [../docs/wlde/README.md](../docs/wlde/README.md)
- UI renderer capability map: [../docs/wl_ui/backends.md](../docs/wl_ui/backends.md)
- Legacy C UI API: [../docs/wl_ui/C/README.md](../docs/wl_ui/C/README.md) and [../docs/wl_ui/C/styling.md](../docs/wl_ui/C/styling.md)
- Build system, shared output/cache layout and GitHub Actions: [architecture/build-and-ci.md](architecture/build-and-ci.md)
- Runtime/process/IPC contracts: [architecture/runtime-contracts.md](architecture/runtime-contracts.md)
- Documentation standards: [architecture/documentation-standard.md](architecture/documentation-standard.md)
- Appearance/Icon Engine: [architecture/appearance-engine.md](architecture/appearance-engine.md)
- File Explorer Customization: [architecture/explorer-customization.md](architecture/explorer-customization.md)
- Audio & Media Experience: [architecture/audio-experience.md](architecture/audio-experience.md)
- Clipboard Experience: [architecture/clipboard-experience.md](architecture/clipboard-experience.md)
- Profiles and Optimization: [architecture/profiles-and-optimization.md](architecture/profiles-and-optimization.md)
- WLWM: [architecture/wlwm.md](architecture/wlwm.md)
- Animation libraries: [architecture/animation-suite.md](architecture/animation-suite.md)
- Traton — versioned Windows object paths, Shell/Win32/DWM providers, normalized events, XML profiles and Quirks: [architecture/traton.md](architecture/traton.md)
- Vector animation and SVG contract: [architecture/vector-animation.md](architecture/vector-animation.md)
- CPUv/GPUv resource-governor architecture: [architecture/resource-governors.md](architecture/resource-governors.md)
- WLDE: [architecture/wlde.md](architecture/wlde.md)
- Explorer Desktop IFolderView acquisition (M0): [architecture/desktop-view-acquisition.md](architecture/desktop-view-acquisition.md)
- WLDE Plan B — WinLook-owned ExplorerBrowser view host: [architecture/desktop-browser-hosting.md](architecture/desktop-browser-hosting.md)
- WLT: [architecture/wlt.md](architecture/wlt.md)
- WLOSDE / WLDM: [architecture/wlosde-wldm.md](architecture/wlosde-wldm.md)
- Standby/session security: [architecture/standby-security.md](architecture/standby-security.md)
- Extensions/community ecosystem: [architecture/extensions.md](architecture/extensions.md)
- Restoration/uninstaller: [architecture/restoration.md](architecture/restoration.md)
- Compatibility test strategy: [compatibility/test-strategy.md](compatibility/test-strategy.md)
- Source ledger: [references/SOURCES.md](references/SOURCES.md)
- Windows integration research catalogue (reference only): [research-v9.md](research/research-v9.md), [agent usage guide](research/README.md), and [first-pass review](research/research-v9-review.md)
- Durable workspace notes: [workspace.md](workspace.md)


## Current target source layout
- Complete Windows 10 Manager application: `rust/win10/`.
- Shared modern BGW executable: `rust/bgw/` plus its hosted runtime `rust/library/wl_bgw_runtime/`.
- Complete Windows 11 application: `rust/win11/`.
- Complete Windows 95 application: `C/win95/`.
- Shared libraries: `rust/library/` and `C/library/`; optional Tauri host adapter: `rust/adapters/wl_ui_tauri2/`.
- Root planning, build runner and workflows: `plan/`, `build.py` and `.github/workflows/`.
- Shared libraries now live under `rust/library/` and `C/library/`; historical `crates/` and `legacy/` prototype copies are scheduled for removal as part of this migration.

## Shared library implementation
- Rust: [`wl_animate`](../rust/library/wl_animate/README.md), [`wl_traton` (Traton)](../rust/library/wl_traton/README.md), [`wl_cpuv`](../rust/library/wl_cpuv/README.md), [`wl_gpuv`](../rust/library/wl_gpuv/README.md), [`wl_wlde`](../rust/library/wl_wlde/README.md), modern [`wl_wlde_win32`](../rust/library/wl_wlde_win32/README.md) platform adapter, [`wl_bgw_runtime`](../rust/library/wl_bgw_runtime/README.md), and public [`wl_ui`](../rust/library/wl_ui/README.md).
- C: [`wl_Lanimate`](../C/library/wl_Lanimate/README.md), [`wl_Lcpuv`](../C/library/wl_Lcpuv/README.md), [`wl_Lgpuv`](../C/library/wl_Lgpuv/README.md), [`wl_Lwlde`](../C/library/wl_Lwlde/README.md), and legacy Win32 [`wl_Lui`](../C/library/wl_Lui/README.md).
- UI backend paths: `wl_ui::windows10`, `wl_ui::windows11`, `wl_ui::tauri2`, and experimental `wl_ui::windows7` / `windows8` / `windows81`.
- Vector/SVG contract: [Vector Animation](architecture/vector-animation.md).
- Plan B owned Shell-view host, bounded IFolderView snapshots and transient coordinate semantics: [desktop-browser-hosting.md](architecture/desktop-browser-hosting.md), [wl_wlde_win32 adapter](../rust/library/wl_wlde_win32/README.md) and [source ledger](references/SOURCES.md).
- Desktop inventory, filesystem identity/rename semantics and Explorer bridge constraints: [WLDE architecture](architecture/wlde.md), [Explorer customization](architecture/explorer-customization.md), and [wl_wlde_win32 adapter](../rust/library/wl_wlde_win32/README.md).
- Read-only Shell icon acquisition, bounded black/white-probe RGBA rasterization, GDI synchronization and ownership/alpha rules: [wl_wlde_win32 adapter](../rust/library/wl_wlde_win32/README.md), [WLDE architecture](architecture/wlde.md) and [source ledger](references/SOURCES.md).
- BGW memory-only Shell icon worker, STA COM message pump and bounded LRU cache: [BGW runtime](../rust/library/wl_bgw_runtime/README.md), [WLDE architecture](architecture/wlde.md) and [source ledger](references/SOURCES.md).
- Local Group/layout persistence, identity-aware validation and BGW restore loading: [WLDE architecture](architecture/wlde.md) and [BGW runtime](../rust/library/wl_bgw_runtime/README.md).
- Resource-governor contract: [CPUv/GPUv](architecture/resource-governors.md).
- UI structure and selection rules: [Manager UI Architecture](architecture/ui-architecture.md).

## Active WLDE bridge handoff — 2026-11-17

- Active PR: [#13 — read-only Explorer Desktop bridge and external engine adapters](https://github.com/Kate-alt-69/WinLook/pull/13), branch `feat/wlde-shell-namespace-inventory`. The implementation parent reviewed for this checkpoint is `0083a4ee35e7d34a3c26606310818013d5e0df5b`; the branch is synchronized with `main` at `a3b258bd77c5b915547b527117c20ee3d4c0de8c`. Always verify the live PR head and checks before continuing.
- Current implementation scope, status and dependency-ordered M0–M6 gates: [workspace memory](workspace.md).
- Explorer acquisition evidence and manual validation procedure: [desktop-view-acquisition.md](architecture/desktop-view-acquisition.md). M0 remains PARTIAL until the interactive Windows probe and supported-build matrix pass.
- External Lively/Rainmeter/Wallpaper Engine contract, capability matrix and follow-up: [wlde-integrations.md](architecture/wlde-integrations.md). Lively and Rainmeter have typed public-CLI adapters; authenticated Manager/BGW IPC, process completion acknowledgement, install/publisher/version discovery and runtime presenter arbitration are not implemented.
- The current main branch also contains the approved `wl_translation` architecture direction: [wl-translation.md](architecture/wl-translation.md). The crate/parser are still planned, not implemented; do not claim PR #13 wires through it.
- CI on the reviewed implementation parent: Security analysis, Documentation validation, Shared library verification, Windows 10 build, Windows 11 build, BGW build, and repeated build stress all succeeded. Dependency Review was skipped by its configured prerequisite path. A documentation-only sync triggers fresh checks on the resulting merge commit.
- Agent attribution: every continuing agent records its own Chat Name, date, exact branch/head, PR and verification state in its checkpoint.

## Resume rules
1. Re-read the current user request and current repository files. This index is navigation, not authority over new instructions.
2. Distinguish accepted product decisions, proposals, verified platform facts and unresolved research.
3. Every API claim needs a primary source link. Third-party behaviour claims need upstream docs/source.
4. Never assume an API is available on Windows 95 because it appears in a modern Win32 header or example.
5. Read the target OS page before proposing APIs, compiler flags, imports or process techniques.
6. Update the source ledger when a decision depends on new research.
7. Do not create Final-Plan.md unless explicitly requested.

- Proposed Explorer Desktop Bridge write-ahead restoration journal, transaction ordering, typed ownership proof and crash/fault-injection acceptance gates: [restoration architecture](architecture/restoration.md) and [WLDE source ledger](references/SOURCES.md).
