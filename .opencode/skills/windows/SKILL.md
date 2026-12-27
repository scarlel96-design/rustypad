---
name: windows
description: Windows API, DWM, DPI, IME, native dialogs, Unicode paths and platform limits for rustypad on Windows 11 x64.
---

# Windows platform notes

Use for Win32, DWM, dialogs, DPI, IME, paths, process liveness or packaging
platform questions. Target: Windows 11 x64; non-UI logic kept portable.

## Verified API usage in the repository

- `windows` crate 0.62.2 direct dependency with features: `Win32_Foundation`,
  `Win32_Globalization`, `Win32_Graphics_Dwm`, `Win32_System_Com`,
  `Win32_System_Registry`, `Win32_System_Threading`,
  `Win32_UI_Controls_Dialogs`, `Win32_UI_Shell` (plus transitive features).
- Every `unsafe` block must have a `// SAFETY:` comment and justification.
  Current unsafe sites: `src/file_dialog.rs` (common dialogs + STA COM thread),
  `src/i18n.rs` (`GetUserDefaultUILanguage`), `src/materials.rs` (DWM build
  read / dark mode / backdrop), `src/recovery.rs` (`OpenProcess` +
  `GetExitCodeProcess` + `CloseHandle`), `src/theme.rs` (registry accent read),
  vendor renderer patch.
- `raw-window-handle` 0.6 obtains native HWND from GPUI `Window`
  (`materials::hwnd_of`, `file_dialog` owner handle).
- Native Open / Save As common dialogs (`src/file_dialog.rs`): `GetOpenFileNameW`
  / `GetSaveFileNameW` on a dedicated STA thread with owner HWND, localized
  titles/filters supplied by the app; no shell/Explorer context-menu hacks.
- DWM/window materials (`src/materials.rs`): `DWMWA_SYSTEMBACKDROP_TYPE`
  values 1 none / 2 Mica / 3 Acrylic / 4 Mica Alt; `DWMWA_USE_IMMERSIVE_DARK_MODE`;
  Windows build read-only from `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion`
  (`CurrentBuild`/`CurrentBuildNumber`; fallback 0 means capable and DWM decides).
- System accent: read-only `RegGetValueW` on
  `HKCU\Software\Microsoft\Windows\DWM\AccentColor`. No registry writes.
- UI language: `GetUserDefaultUILanguage` read-only. Supported UI languages are
  English and Russian; unknown codes fall back to English.
- Process liveness for recovery (`src/recovery.rs`): `OpenProcess(
  PROCESS_QUERY_LIMITED_INFORMATION, false, pid)`, `GetExitCodeProcess`
  (`STILL_ACTIVE == 259`), `CloseHandle`; `ERROR_ACCESS_DENIED` treated as
  process alive (another user/owner). PID 0 is not alive. Conservative by
  design: PID reuse, exit code 259 or access denied can keep a dead snapshot
  from being offered (text is never overwritten or deleted on that basis).

## DPI, scaling and IME

- GPUI coordinates are logical pixels; Windows DPI scaling is applied by GPUI.
  Only `text_percent / 100` (87, 93, 100, 112, 125) multiplies UI
  fonts/dimensions (`BASE_UI_SIZE`, `BASE_EDITOR_SIZE`, title bar 40 px,
  caption width 46 px, status 28 px, menus measured from localized labels).
  Never multiply DPI again.
- Verified at 100% DPI. Windows 125%/150% DPI is **manual/unverified** on the
  owner's display unless actually run.
- Physical Cyrillic keyboard/IME composition, emoji, selection, clipboard,
  drag/resize/snap, Alt+F4 are manual checklist items (the owner's local,
  Git-ignored `docs/MANUAL_TESTING.md`); do not claim hardware/IME verification
  without real testing.

## Paths and Unicode

- Use `PathBuf`/`OsString`/`OsStr` for filesystem paths; no lossy conversion in
  file operations. CLI parser uses `OsString` and supports spaces, Cyrillic,
  Unicode, relative/absolute paths, `--open <path>` and literal `--`.
- File dialog path conversion must stay UTF-16 safe; avoid panics on unusual
  paths. Never use `.unwrap()`/`.expect()` on user paths/filesystem data.
- Settings `%APPDATA%\rustypad\settings.json` (legacy
  `%APPDATA%\RustyPad\settings.json` read fallback only); recovery
  `%LOCALAPPDATA%\rustypad\recovery`; override for tests/isolated stand is
  `RUSTYPAD_CONFIG_DIR` (settings + recovery beside it). Never write settings
  or recovery inside the versioned add-on folder.
- `RUSTYFILES_LOOK` env var overrides look path; else two folders above exe
  folder (`<add-ons>\<id>\<version>\rustypad.exe` → `<add-ons>\look.json`).

## Limits and cautions

- No code signing, no admin requirement, no autostart/tasks/services/registry
  writes/file associations; no network client in rustypad.
- Windows atomic rename replaces target but does not preserve NTFS ACLs, ADS,
  hidden attributes, hand-set permissions or hard links, and replaces a
  symbolic link itself instead of updating the link target; read-only targets
  are refused; atomic temp file is a sibling with `create_new` and `sync_all`.
  Maintainer-requested fix (resolve symlink, `ReplaceFileW` for existing files,
  regression tests) is planned for 0.2.0, not implemented (maintainer feedback
  PR #7018).
- No single-instance lock; multiple rustypad processes are allowed. Recovery
  snapshots are multi-instance safe (canonical `recovery-<pid>-<stamp>.json`
  identity, checked single-record removal, no folder-wide deletion; live PIDs
  never offered). Settings are a single shared `settings.json` (last writer
  wins) — keep multi-instance effects in mind.
- ARM64 not built or verified; never claim/support it without real build and
  hardware testing.
- `GetOpenFileNameW`/`GetSaveFileNameW` legacy common dialogs are the current
  0.1.0 implementation; they are **not** intercepted by RustyFiles' per-user
  COM `IFileOpenDialog`/`IFileSaveDialog` hook (not a documented add-on API),
  so RustyFiles' own picker is not shown. Planned 0.2.0 switch to COM
  `IFileOpenDialog`/`IFileSaveDialog` (not implemented) must preserve the STA
  thread and owner HWND and localized labels; verify hook on/off and
  RustyFiles running/not.
