# Architecture

This document describes how rustypad is put together and why, so a new
developer or AI agent can continue without reading chat history. The released
version is 0.1.0; uncommitted 0.2.0 changes in the working tree (COM file
dialogs and symlink-aware/`ReplaceFileW` saves) are marked where they differ
from 0.1.0. Agent-team configuration (`opencode.jsonc`, `.opencode/`, ignored
`.agent/`) is separate from the product binary and described in
`docs/AGENT_SYSTEM.md`.

## Overview

rustypad is a single-binary Windows desktop application. The UI is drawn with
GPUI 0.3.0 (GPU-accelerated native Windows composition). Multiline editing is
delegated to `gpui-component`'s editing engine (`TextareaState`); the title bar,
menus, status bar, dialogs and palette are implemented in this repository.

The code is split so that file safety, look parsing, appearance priority,
localization, recovery, and material decisions can be tested without creating a
window:

```text
src/
  main.rs        Windows GUI entry point (windows_subsystem = "windows")
  lib.rs         Module exports and run()
  cli.rs         Startup arguments (--theme, --lang, --open, --, path)
  file_io.rs     Safe file reading/writing, encodings, fingerprints, symlink resolution, ReplaceFileW
  file_dialog.rs COM IFileOpenDialog/IFileSaveDialog dialogs, picker session env cleanup
  document.rs    Document metadata, modified check, cursor helpers
  look.rs        look.json schema, hex colours, path resolution, watcher
  theme.rs       Appearance priority, semantic palettes, fonts, component theme
  materials.rs   Real Windows materials + HyperGlass (rf-glass) + fallbacks
  settings.rs    JSON preferences outside the add-on folder
  i18n.rs        English/Russian strings and localized file errors
  recovery.rs    Local unsaved-text snapshots and restore selection
  assets.rs      Embedded original SVG icons (AssetSource)
  app.rs         Editor view, menus, dialogs, look/glass polling, rendering
vendor/
  gpui_renderer_d3d11/  Official 0.3.0 renderer with one-line topmost-target patch
assets/          icon.svg, icon-*.png, rustypad.ico, rc, title-bar icons
tests/           file_io.rs, startup.rs, recovery.rs, common/mod.rs
scripts/         Owner PowerShell scripts (setup/run/check/build/package/
                 addon-check/test-addon/test-addon-lifecycle/test-recovery-e2e)
docs/            Status, architecture, integration, compliance, testing, release
```

## Startup and data flow

```text
app::run ──► file_dialog::use_default_picker_session (clears inherited
             RUSTYFILES_CONFIG_DIR / RUSTYFILES_INSTANCE /
             RUSTYFILES_MULTI_INSTANCE once before threads; leaves RUSTYFILES_LOOK)
args ──► cli::parse_startup_args ──► StartupOptions { path, theme, lang }
settings.json ──► Settings::load ──┐
RUSTYFILES_LOOK / exe-relative path ──► LookWatcher::load_initial ──┤
                                                                    ▼
                                          theme::resolve_appearance(priority rules)
                                                                    │
                                       fonts, language, material, palette
                                                                    ▼
Editor::new(window) ──► Materials::sync (DWM / rf-glass) ──► apply_component_theme
       │
       ├─ open startup path or offer RecoveryRecord
       ├─ start_look_poll (500 ms, only when a look path exists)
       ├─ start_glass_poll (50 ms while Starting, 500 ms while Running)
       └─ InputEvent::Change ──► modified flag, title, recovery schedule
                                 (900 ms trailing + 2 s max interval)
```

Startup order for recovery: `Settings::recovery_dir()` →
`recovery::cleanup_stale_temps` (salvages/removes only dead-owner canonical
`.json.tmp` files; a non-zero failure count becomes `recovery_cleanup_failed`)
→ `recovery::find_recoverable` (offers at most one dead-process snapshot) →
editor creation.

### Appearance resolver (`theme.rs`)

`theme::resolve_appearance` takes the saved settings, startup theme/language,
the last valid `LookFile`, Windows dark/light state and system accent. Priority:

1. **Explicit local override** (`settings.appearance == Local`): built-in
   palette for the chosen local System/Light/Dark/Black theme; material Solid.
   Typography (font, text percent) and language still follow `look.json` when
   present, so the override changes only theme/colours/material.
2. **Follow RustyFiles** (default) with a valid `look.json`: `theme` (or
   `theme_setting` resolved against Windows if `theme` is missing) selects the
   base palette; `colors` entries override individual semantic colours; `accent`
   overrides the accent; `font`, `text_percent`, `material`, `glass`, and
   `language` are taken from the file. Black forces Solid material and opaque
   colours.
3. **Standalone without `look.json`**: `--theme` if valid, else Windows system
   light/dark; built-in palettes; Solid material; default UI font; 100% text;
   `--lang` or system language.
4. Built-in palettes and colour defaults mirror RustyFiles (`Palette::light`,
   `dark`, `black`); Windows accent is read from `HKCU\Software\Microsoft\
   Windows\DWM\AccentColor` (read-only) for standalone accents.

`SemanticColors` holds the 16 semantic colours. `Palette::new(appearance,
material_see_through, glass_shown)` converts them to GPUI `Hsla`. For Solid and
Black, window/content/card/sidebar backgrounds are composited over the opaque
ground (`#F3F3F3`, `#202020`, `#000000`). For DWM materials the raw alpha colours
are painted over the backdrop. For HyperGlass shown, window/content alpha is
replaced by `glass_washes(dark, surface)` copied from RustyFiles: at `surface`
50 the dark wash is 0.18/0.22 and light 0.20/0.35; 0 is clear and 100 reaches
0.40/0.45 (dark) or 0.30/0.50 (light).

The derived roles (`accent_hover`, `accent_pressed`, `accent_soft`, `backdrop`,
scrollbar thumbs, close-button colours) are derived from the semantic palette;
no independent brand colour is hard-coded in the chrome.

### Theme and fonts

- `theme::resolve_fonts(cx, requested)` checks installed families with GPUI's
  text system: requested look font first, then Segoe UI Variable Text / Segoe UI
  (or platform equivalents), falling back to `.SystemUIFont`. The editing
  surface keeps a dedicated monospace family (Cascadia Mono, Cascadia Code,
  Consolas, Courier New).
- `theme::apply_component_theme(cx, palette, fonts)` sets GPUI component colours,
  mono/UI sizes scaled by `text_percent`, radii, caret, selection, scrollbar,
  and highlight background/foreground so the editor never keeps a second theme.
- UI text and controls scale with `text_percent / 100` (87, 93, 100, 112, 125).
  GPUI coordinates are logical pixels, so Windows DPI scaling is applied by GPUI
  and must not be multiplied again. Menu button widths and popup positions are
  measured from localized labels (`window.text_system().layout_line`).

### look.json (`look.rs`)

- Path: `RUSTYFILES_LOOK` if non-empty, otherwise two folders above the program
  folder (`<add-ons>\rustypad\<version>\rustypad.exe` → `<add-ons>\look.json`).
- `parse` reads version 1 leniently: unknown fields ignored; unknown bad values
  for optional fields become `None`; `#RRGGBB` / `#RRGGBBAA` required for
  colours; text size rounded and clamped to 75..=125; glass values clamped
  0..=100 with per-field defaults; `glass` kept only with material `glass`;
  missing version treated as 1; unsupported version is an error.
- `LookWatcher` reads the watched file every 500 ms and compares bytes, so
  atomic replacement is always noticed even when size/time match. Missing,
  locked, empty, malformed, or future-version files return no event and keep
  `last_good`. A valid file that resolves to the same appearance causes no
  repaint; `recompute_appearance` compares the full `ResolvedAppearance`.
- Live application never recreates the editor entity; only palette, fonts,
  language, material and title are updated.

### Materials (`materials.rs`)

- `effective_material(requested, black_theme, build, glass_failed)` is pure:
  Black → Solid; Mica/MicaAlt/Acrylic below Windows 11 22H2 (build 22621, or
  unknown build 0) → Solid; Glass failure → Acrylic when supported, else Solid.
- `apply_base` on Windows resets/clears the legacy accent policy from GPUI's
  `Transparent` state, sets the DWM immersive dark-mode attribute to the active
  theme (so light Mica is light), and applies `DWMWA_SYSTEMBACKDROP_TYPE`:
  2 Mica, 3 Acrylic, 4 Mica Alt, 1 none (Solid). GPUI's
  `set_background_appearance` updates its own transparent-clear state.
- HyperGlass: `rf-glass` pinned to RustyFiles commit `d8a815d...`. While
  Starting, base Mica (or Solid without Mica) is kept. Once the engine reports
  `Running`, the DWM backdrop is cleared, GPUI background becomes `Transparent`,
  and `Palette` switches to glass washes. On `Failed`, `rf-glass` is detached
  and Acrylic/Solid is applied. `Drop` and material change detach the engine.
- `rf_glass::set_look` receives frost/tint/refraction/saturation; `surface` is
  applied only as the palette wash strength.
- `vendor/gpui_renderer_d3d11`: official 0.3.0 with `CreateTargetForHwnd(hwnd,
  true)` so GPUI content uses the topmost DirectComposition target, allowing
  `rf-glass` to create the lower (`topmost = false`) glass target; without this
  rf-glass fails with `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED`. This matches
  RustyFiles' `rf-gpui` fork change. Wired via `[patch.crates-io]`.

### CLI (`cli.rs`)

- `--theme <system|light|dark|black>` and `--theme=...`.
- `--lang <code|system>` and `--lang=...`.
- `--open <path>` and `--open=...`; literal `--` ends flag parsing.
- One optional positional path; first wins; empty ignored.
- Known options only consume a following value if it is not flag-like, so
  `--theme --lang ru` does not eat `--lang`.
- Unknown flags ignored: `--name=value` consumes nothing; unknown long
  `--name value` tentatively consumes one non-flag word so a future flag's
  value cannot become a file path; unknown short flags consume nothing. Use
  `--open` or `--` to disambiguate a path after an unknown boolean long flag.

### Settings (`settings.rs`)

- Default `%APPDATA%\rustypad\settings.json`; non-Windows XDG config.
- `RUSTYPAD_CONFIG_DIR` overrides settings path (`<dir>\settings.json`) and
  recovery (`<dir>\recovery`), used by tests and the isolated stand.
- Schema: `appearance` (`follow_rusty_files` default or `local`), `theme`
  (`system|light|dark|black`, used only when local), `word_wrap`.
- Lenient parse: broken/unknown values fall back safely; `appearance` only
  becomes `local` when explicitly `"local"`.
- Legacy 0.1.0 `%APPDATA%\RustyPad\settings.json` (`theme`, `word_wrap`) is
  read as fallback when the new file does not exist; appearance stays Follow,
  so an old local theme never blocks look synchronization. Saving writes only
  the new path; legacy file is left untouched.

### Localization (`i18n.rs`)

All fixed UI strings are `Key` variants with English and Russian arms.
`resolve_language(code, system)` treats `None`/`system` as Windows UI language,
maps `en*`/`ru*` prefixes to supported languages, and returns English for any
unsupported language. File errors are formatted in `read_error_message` /
`save_error_message`; conflict/unsaved/recovery messages have helpers. Native
dialog titles and filter labels are localized by the app and passed into
`file_dialog`. `GetUserDefaultUILanguage` is used on Windows.

### Recovery (`recovery.rs`, `app.rs`)

- Directory: `<RUSTYPAD_CONFIG_DIR>\recovery` when overridden, else
  `%LOCALAPPDATA%\rustypad\recovery` on Windows.
- Snapshot v1 JSON (`RecoveryRecord`): `version` (1), `pid`, `stamp`,
  `saved_at_ms`, `original_path` (optional), `encoding`, `line_ending`, `text`
  (normalized `\n`). File name is canonical
  `recovery-<pid>-<stamp>.json` (plain decimal digits, no leading zeros).
  `read_record` accepts a file only when the name parses canonically and the
  JSON has version 1 with matching `pid`/`stamp`; corrupt, incomplete,
  future-version, mismatched and non-canonical files are ignored and preserved.
  Empty-text records are readable and listed but never offered.
- Writing: `write_record` (used by the timers) and `write_record_synced` (used
  by restore handoff and pre-prompt flush) create `<name>.json.tmp` with
  `File::create` + `write_all` (+ `sync_all` when synced), then rename
  atomically; on failure the temp is removed and the previous final snapshot is
  left untouched. Writes are synchronous on the UI thread in 0.1.0.
- While modified and non-empty, typing marks the snapshot dirty and arms a
  900 ms trailing debounce (`RECOVERY_DEBOUNCE`) plus a single 2 s
  max-interval watchdog (`RECOVERY_MAX_INTERVAL`) that fires once while typing
  continues without a pause (no leading write on the first keystroke).
- `flush_recovery_sync` is called before every unsaved-changes prompt (window
  close and menu New/Open/Exit): it cancels the timers and, if dirty, write
  failed, or the recorded snapshot file is missing, rewrites the snapshot
  synced. `session_path` is updated only after a successful write; failures
  keep any previous known-good path, leave the document dirty and set
  `write_failed`.
- Startup `cleanup_stale_temps_in`: considers only canonical
  `recovery-<pid>-<stamp>.json.tmp` whose PID is dead and not the current
  process. A complete, valid, non-empty dead-owner temp is promoted (renamed)
  when no final exists or the existing final is older; a redundant older temp
  beside a valid final with `saved_at_ms >=` is removed. Partial/corrupt/empty/
  future/mismatched temps, corrupt/future/mismatched finals, live-owner temps
  and unrelated files are preserved. Failures are counted in
  `TempCleanupReport { promoted, removed, failed }`; a non-zero `failed` keeps
  the "Old recovery copy not removed" status warning until the next start.
- Startup offer: `find_recoverable` picks the newest non-empty snapshot whose
  PID is not alive and not the current process. Only one dead snapshot is
  offered per start; siblings are preserved for later starts.
- Restore: `handoff_restore(dir, source, new_record)` first writes and
  `sync_all`-flushes the restored document's own snapshot (current PID/stamp,
  same text/encoding/line ending, `original_path: None`), then checked-removes
  the offered source only if the file still equals `source`. Result
  `RestoreHandoff { new_path, source_removed, source_cleanup_error }`:
  missing/changed source is benign (`false/false`); removal I/O error sets
  `source_cleanup_error` while the restore still succeeds. Empty text or a
  colliding destination path is rejected before touching disk. A handoff write
  failure leaves the dialog open with an inline localized danger error and
  leaves the source, document, editor and session untouched. The restored text
  opens as a new untitled modified document and never overwrites the original
  path.
- Discard: `remove_record_checked` removes only the offered record when it
  equals the offered `RecoveryRecord`; an I/O error keeps the dialog open with
  an inline error; Not Now/Escape keeps the snapshot. `pending_source` tracks a
  source whose cleanup after handoff failed or was missing; the next successful
  snapshot write or clear retries checked removal and reports failures.
- Cleanup on lifecycle: successful save, load, New, discard, or clean close
  clears only this session's snapshot (`remove_record`, re-tracked on failure)
  and any `pending_source`; other instances' or offered/sibling snapshots are
  never touched. No folder-wide deletion exists.
- Surfaced failures (no document text/paths in messages): status bar danger
  label `Recovery copy not saved` / `Копия не сохранена` when modified and
  `write_failed`; `Old recovery copy not removed` / `Старая копия не удалена`
  when cleanup failed (own/pending source, or the startup stale-temp cleanup);
  the unsaved prompt appends `RecoveryCloseWarning` when `write_failed`; the
  recovery dialog shows inline `RecoveryRestoreFailed` / `RecoveryDiscardFailed`.
- `process_alive(pid)` on Windows: `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)`
  + `GetExitCodeProcess` (`STILL_ACTIVE == 259`); `ERROR_ACCESS_DENIED` is
  treated as alive (conservative). `pid == 0` is dead. PID reuse, exit code
  259 or access denied can keep a dead snapshot from being offered (never
  overwrite live data).
- Snapshots are the only place document text is stored on disk; they are never
  written to settings, logs, error messages, or the add-on folder.

## File dialogs (`file_dialog.rs`)

The unreleased 0.2.0 working tree (2026-12-28) replaced the legacy 0.1.0
`comdlg32` dialogs (`GetOpenFileNameW`/`GetSaveFileNameW`) with the COM Common
Item Dialogs:

- `IFileOpenDialog` / `IFileSaveDialog` are created with `CoCreateInstance` on
  a dedicated STA thread (`COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE`,
  balanced `CoUninitialize`); the UI thread stays free while a GPUI background
  task awaits the result. The owner HWND comes from GPUI
  (`raw-window-handle`); `Show` is modal to the rustypad window.
- Localized title, filter labels and file-name patterns are passed from `i18n`:
  Open has a text-files filter (`*.txt;*.md;*.log;*.csv;*.json;*.toml;*.xml;
  *.yaml;*.yml`) plus All files; Save As has a single All files filter (the
  suggested name already carries `.txt`, so any extension is kept and no
  default extension is forced).
- Options: Open sets `FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST |
  FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR`; Save As sets
  `FOS_FORCEFILESYSTEM | FOS_OVERWRITEPROMPT | FOS_PATHMUSTEXIST |
  FOS_NOCHANGEDIR | FOS_NOREADONLYRETURN`. Existing Windows dialog defaults are
  preserved (`GetOptions` then `SetOptions`).
- Starting folder: the current document's folder, else Documents (or the
  profile folder as fallback) via `SHGetKnownFolderPath`; `SetFolder` uses
  `SHCreateItemFromParsingName` with the `\\?\` verbatim prefix stripped
  (`\\?\UNC\server\share` → `\\server\share`), because the shell parsing
  function rejects verbatim paths. A folder that cannot be resolved is ignored
  and Windows' default starting folder is used. Save As sets the initial file
  name with `SetFileName`.
- Result: `Show` success → `GetResult` → `IShellItem::GetDisplayName(
  SIGDN_FILESYSPATH)` copied into a `PathBuf` and freed with `CoTaskMemFree`;
  single selection; cancel (including `ERROR_CANCELLED`) and any dialog error
  return `None`.
- Features in `Cargo.toml` (`windows` 0.62.2, unchanged version; `Cargo.lock`
  unchanged, no new crates): `Win32_UI_Shell` + `Win32_UI_Shell_Common` (and
  `Win32_System_Com`); `Win32_UI_Controls_Dialogs` was removed.
  `Win32_Storage_FileSystem`, `Win32_Security` and
  `Win32_Security_Authorization` are used by save/`ReplaceFileW` and its DACL
  test.

RustyFiles' own Open/Save picker is **not a documented add-on API**: it is a
per-user (HKCU) COM hook (`rustyfiles_dialog.dll`) for `FileOpenDialog`/
`FileSaveDialog` (`IFileOpenDialog`/`IFileSaveDialog`) that forwards to
`rustyfiles.exe --pick <pipe>` (details in `docs/INTEGRATION.md` §3.1). Because
rustypad now uses those COM dialogs, the hook intercepts them: with the user's
RustyFiles integration enabled, its picker appears (in the running RustyFiles
process); otherwise the modern standard Windows dialog is shown.

- `use_default_picker_session` runs once at the very start of `app::run`,
  before any threads exist, and removes inherited `RUSTYFILES_CONFIG_DIR`,
  `RUSTYFILES_INSTANCE` and `RUSTYFILES_MULTI_INSTANCE` (the same environment
  approach as RustyNotes). The hook spawns the picker with rustypad's
  environment; clearing these variables lets the picker reach the normal
  RustyFiles session even when rustypad was started by an isolated test copy or
  multi-instance launch. `RUSTYFILES_LOOK` is deliberately left alone.
- An earlier note claiming `IFileDialog` was "blocked on the dev Windows 11
  build / before creating a window" turned out to be a test-harness artifact
  (the picker opens in a separate RustyFiles process). Live checks on
  2026-12-28 (isolated `RUSTYPAD_CONFIG_DIR`, screenshots in ignored
  `.agent/reports/live-dialog-*.png`) passed 8 scenarios: hook ON Open EN/RU and
  Save As EN showed the RustyFiles picker in the existing RustyFiles session
  (new GPUI window in the RustyFiles PID); hook OFF via
  `RUSTYFILES_WINDOWS_DIALOG=1` (Open EN/RU, Save As EN),
  `RUSTYFILES_DIALOG_OFF=1` Open, and with the three isolation variables set
  showed the standard modern Windows `#32770` dialog in rustypad or reached the
  normal RustyFiles session, respectively. In every scenario the rustypad owner
  window was disabled while modal, Escape closed the dialog, the owner was
  re-enabled and the app stayed alive. A functional Save As to a new name
  (`copy.txt`) wrote the typed text and retitled the window to `copy.txt -
  rustypad`; overwriting an existing `note.txt` required the overwrite prompt
  and a second Enter. Screenshots confirm the picker's File name box with
  `Untitled.txt` / All files and the localized Russian filter `Текстовые
  файлы (...)` and Russian Open title `Открыть`.
- Not yet tested live: RustyFiles not running (the picker-only `--pick`
  process), selecting an existing file in the RustyFiles picker through the
  picker (an automated click attempt did not select), the real isolated
  `test-addon.bat` stand and the full lifecycle flow. Manual verification is
  listed in the owner's local `docs/MANUAL_TESTING.md`.

## File safety (`file_io.rs`)

1. Reading checks metadata first, rejects directories and files >16 MiB
   (`MAX_FILE_SIZE`), applies a hard `take(MAX+1)` cap, detects UTF-32/UTF-16
   BOMs before binary checks, strips UTF-8 BOM, refuses NUL bytes, invalid
   UTF-8, and disallowed control characters, detects dominant line ending
   (CRLF wins ties, default CRLF), normalizes to LF, and records the
   `DiskFingerprint` (raw length, mtime, SHA-256, and
   `resolved_target: Option<PathBuf>` — the resolved final path captured at
   load/save time when available).
2. Writing resolves the logical path to its target and verifies the resolved
   target, then writes and replaces:
   - **Resolution (`resolve_target`)**: `std::path::absolute`, then per loop
     iteration canonicalize the parent folder (following intermediate symbolic
     links and directory junctions), inspect the leaf with `symlink_metadata`,
     and follow a leaf symbolic link via `read_link` (absolute targets used as
     is, relative targets joined to the canonical parent; root-relative joins
     behave like Windows) up to `MAX_SYMLINK_HOPS = 64`. The result is the
     resolved non-link path plus whether an entry exists there. A dangling
     leaf link resolves to its missing target path. Missing parent →
     `ParentMissing`; access denied → `PermissionDenied`; loop/too deep
     (Windows error 1921, Unix `ELOOP`) or >64 hops → `SymlinkLoop`; other
     I/O → `SaveError::Io`. The link itself is never replaced or deleted.
   - **Checks**: `SaveExpectation` (`Absent`, `ConfirmedOverwrite`,
     `Match(fingerprint)`), read-only and directory checks run against the
     resolved target; the logical path is kept in `document.path`, the window
     title, dialogs and error messages (e.g. `ReadOnly()` carries the logical
     link path). `Match` compares the saved `resolved_target` with the current
     resolved path first: a retargeted link (even with identical content, length
     and mtime) → `ConflictKind::Retargeted`; a missing target →
     `Conflict(DeletedExternally)`; directory → `IsDirectory`; changed
     length/mtime/SHA-256 → `Conflict(ModifiedExternally)`. `Absent` with an
     existing target → `Conflict(Appeared)`. `ConfirmedOverwrite` accepts an
     existing file or a dangling link (saving through it creates the target
     when the target's folder exists); a missing target folder is
     `ParentMissing`.
   - **Temp file and replace**: a unique sibling temp
     `.name.rustypad-<pid>-<attempt>.tmp` (`create_new`, up to 100 attempts) is
     created in the resolved target's folder, written with `write_all` +
     `sync_all`, and closed. The expectation/resolution is verified again; if
     the resolved target changed in between, the save stops with
     `ConflictKind::Retargeted`. On Windows an existing resolved target is
     replaced with `ReplaceFileW(resolved_target, temp, null, 0, null, null)`
     (flags 0: no `REPLACEFILE_WRITE_THROUGH`, no `IGNORE_*`; no backup name;
     temp in the target folder so the same-volume requirement is met). New or
     absent targets (and non-Windows) use `fs::rename(temp, resolved_target)`.
     Failures remove the temp file and leave the target untouched, except the
     explicit `Replace*` errors below.
   - **What `ReplaceFileW` preserves**: creation time, DACL, alternate data
     streams and hidden attributes (verified by the Windows integration test
     using `icacls` + `GetNamedSecurityInfoW`/
     `ConvertSecurityDescriptorToStringSecurityDescriptorW` SDDL comparison);
     it also preserves short name/object ID/encryption/compression per the
     Windows documentation, but rustypad does not claim or test EFS/encryption/
     compression/owner/SACL preservation, and EFS detection is still not
     implemented. `ReplaceFileW` breaks hard links: other hard-link names keep
     the old content (documented and tested).
   - **Error mapping**: `ReplaceFileW` Win32 2 → `Conflict(DeletedExternally)`
     (not `ParentMissing`), 5/32/33 → `PermissionDenied`, 1175 →
     `ReplaceRemoveFailed`, 1176 → `ReplaceMoveFailed`, 1177 →
     `ReplaceIncomplete`, anything else → `Io`. 1175/1176/1177 keep the temp
     file (`keeps_temporary_file`) and have explicit English/Russian messages
     stating the possible states honestly: 1175 both names kept; 1176 the temp
     holds the new text and the original may be missing or still old because
     no backup name was requested; 1177 the old file was renamed to an unknown
     name in the same folder and the temp holds the new text. The `Replace*`
     errors store and display the temp path without the Windows
     `\\?\`/`\\?\UNC\` verbatim prefix (`display_path`) and say "temporary
     file" / "во временном файле" (no "next to it"/"рядом"). Other failures
     still remove the temp file.
   - **Best-effort race note**: resolution is repeated just before the replace,
     but a link swap between that final re-check and `ReplaceFileW` remains a
     best-effort race (no handle-relative NT API is used).
   - **Path comparison**: `DiskFingerprint.resolved_target` is compared with
     `same_resolved_path` / the public `same_file_path` after resolving links:
     exact equality first; then, for existing paths, exact `fs::canonicalize`
     comparison (on-disk case and long name instead of an 8.3 alias; distinct
     files in case-sensitive Windows folders stay distinct); if exactly one
     path exists they are different; only when both paths are missing or
     cannot be canonicalized does an ASCII-case-insensitive lexical comparison
     apply as a best-effort fallback.
3. UI save flow opens the conflict dialog for external modifications, deletions,
   appeared files and retargeted links, and carries pending actions through
   save prompts. `ConflictKind::Retargeted` uses its own title
   (`ConflictRetargetedTitle`) and message (`conflict_retargeted_message`, EN/RU)
   with only `Cancel` and `Reload from Disk` (no overwrite button); the message
   states that rustypad did not write to the new target. The app's
   same-document check (`same_as_current_path`) uses `file_io::same_file_path`.

## UI (`app.rs`)

- `Editor` entity holds document metadata, editor `Entity<TextareaState>`,
  dialog/menu state, settings, resolved appearance, fonts, language, look
  watcher, `Materials`, recovery state, and focus handles.
- Title bar: 40 px × scale, dynamic brand width, measured menu buttons,
  centered document title with modified dot, 46 px × scale caption buttons using
  `WindowControlArea`. Caption buttons rely on Windows hit-testing; close is
  intercepted via `window.on_window_should_close` for unsaved prompts.
- Menus: in-window overlay; opening focuses root (typing cannot edit behind);
  click backdrop/Escape closes; Settings menu has Appearance (Follow RustyFiles)
  and local theme options with check marks; toggling saves settings and
  re-resolves appearance immediately. Popup/card uses semantic `card` colour.
- Dialogs: `.occlude()`d backdrop, focused card with `rustypadDialog` key
  context (`Enter` confirm, `Escape` cancel), localized titles/messages, scale
  aware wrapping buttons. Recovered dialog keeps snapshot on Escape/Not Now.
- Status bar: localized `New document`, cursor position, encoding/line ending
  labels, a danger-coloured recovery warning when a snapshot write or cleanup
  failed (`RecoveryStatusFailed` / `RecoveryCleanupFailed`), localized state.
- Recovery dialog: inline danger-coloured `RecoveryRestoreFailed` /
  `RecoveryDiscardFailed` message inside the card when a Restore/Discard action
  failed; the dialog stays open and the offered snapshot remains for retry.
- Conflict dialog: variants for `ModifiedExternally`, `DeletedExternally`,
  `Appeared` and `Retargeted`. `Retargeted` has its own title/message and only
  `Cancel` + `Reload from Disk` (no overwrite button); saving does not write to
  the new link target.
- Unsaved-changes dialog: message from `i18n::unsaved_message(lang,
  recovery_write_failed)`, which appends `RecoveryCloseWarning` when the latest
  text could not be copied to the recovery folder.
- Window title: `*Name - rustypad` (localized Untitled when no path).
- Menus/dialogs/editor use semantic palette; chrome never hard-codes theme
  colours. Window materials and palette state are synchronized in
  `recompute_appearance`, look poll, glass poll, and appearance settings.

## Testing strategy

- Unit tests: cli, file_io helpers (including `ReplaceFileW` error-code
  mapping 2/5/32/33/1175/1176/1177, `keeps_temporary_file` and
  `display_path` verbatim-prefix stripping), document
  cursor, look parsing/colours/path/watcher, theme priority/palettes/alpha
  composition/glass washes/Black, materials fallback table, settings
  parsing/paths/legacy migration, i18n completeness/fallback/errors/unsaved
  recovery warning/retargeted and `Replace*` strings, `file_dialog` helpers
  (UTF-16/filter buffers, owner handle, verbatim prefix stripping), recovery
  roundtrip/corruption/identity checks/handoff/stale-temp cleanup/liveness.
- Integration tests: `tests/file_io.rs` (29), `tests/recovery.rs` (16; real
  child processes, byte-identical isolation checks, handoff, stale temps,
  isolated add-on Remove/Update filesystem simulation) and `tests/startup.rs`
  (6). Current suite total on 2026-12-28: **128 tests** (77 unit + 29 `file_io`
  + 16 `recovery` + 6 `startup`). The new `file_io` tests cover junction folder
  following, hard-link alias old content, Windows `ReplaceFileW` preservation
  of hidden attribute/ADS/DACL/creation time, symlink target/relative-chain
  save, cross-folder symlink save (link in one folder, target in another:
  target updated, no temp debris beside the link, plus Save As over it), Save
  As over a symlink, retargeted-link conflict with identical metadata,
  read-only target behind a symlink, dangling-link policy and symlink loop.
  **8 file-symlink tests skipped their bodies on the non-admin development
  machine** because Developer Mode is off (Windows error 1314; the helper
  prints an explicit `SKIP`, and asserts instead of skipping when `CI` or
  `GITHUB_ACTIONS` is set so CI cannot silently pass). Junction, hard-link and
  `ReplaceFileW` metadata tests ran and passed locally; the symlink tests must
  be confirmed on a symlink-capable machine (Developer Mode or elevated) or CI
  (GitHub `windows-latest` is expected to allow it, not yet actually run).
  Full `check.bat` (`RUSTYPAD_NO_PAUSE=1`) passed on 2026-12-28 (fmt `--check`,
  check, clippy `-D warnings`, tests, debug + release builds, `cargo audit`
  0.23.0 exit 0 with two allowed unmaintained-crate warnings); independent
  reviewer verdict: APPROVE (no BLOCKER/HIGH/MEDIUM) with LOW fixes applied and
  residual risk limited to the symlink tests that could not execute locally.
- 0.2.0 file-dialog live checks (2026-12-28, isolated `RUSTYPAD_CONFIG_DIR`,
  screenshots in ignored `.agent/reports/live-dialog-*.png`): 8 scenarios
  passed — hook ON Open EN/RU + Save As EN opened the RustyFiles picker in the
  running RustyFiles session (new GPUI window in the RustyFiles PID); hook OFF
  (`RUSTYFILES_WINDOWS_DIALOG=1` Open/Save As EN+RU, `RUSTYFILES_DIALOG_OFF=1`
  Open), and with `RUSTYFILES_CONFIG_DIR`/`RUSTYFILES_INSTANCE`/
  `RUSTYFILES_MULTI_INSTANCE` set, showed a standard modern Windows dialog in
  rustypad or still reached the normal RustyFiles session. In every scenario
  the rustypad owner was disabled while modal, Escape closed the dialog, the
  owner was re-enabled and the app stayed alive. Save As to `copy.txt` wrote
  `xhello` and retitled to `copy.txt - rustypad`; overwriting existing
  `note.txt` required the overwrite prompt and a second Enter. Screenshots
  confirm picker File name/`Untitled.txt`/All files and Russian filter
  `Текстовые файлы (...)` and Russian Open title `Открыть`. Not tested live:
  RustyFiles not running (`--pick` process), choosing an existing file through
  the picker (automated click did not select; manual), the real isolated
  `test-addon.bat` stand, and the full lifecycle flow.
- Scripts: `test-recovery-e2e.bat` (`scripts/test-recovery-e2e.ps1`) drives the
  built `rustypad.exe` with real Win32 window messages in an isolated `%TEMP%`
  config (8 checks, `E2E_RECOVERY_OK`); it requires an interactive Windows
  desktop and is not in `check.bat`/CI. `test-addon-lifecycle.bat` is an
  owner-guided isolated Remove/Update simulation under `dist\test-addon` with a
  JSON report (full interactive flow needs owner clicks).
- CI/release verification: `cargo fmt`, check, clippy, tests, release build,
  pinned `cargo-audit` 0.23.0 in `.github/workflows/ci.yml`; `release.yml`
  (build + publish jobs) YAML/AST/mock-tested locally and then verified live on
  the clean-history public repo `thebefast6239/rustypad` (2026-12-27): CI run
  `52125419364` success, Release run `52125424062` both jobs success, release
  `v0.1.0` published with 4 assets by `github-actions[bot]`; final catalog
  entry/patch generated (script fixes `0635357` + `073a5c4`) and upstream
  `addons_page` tests passed 13/13 at `f93bce69` and `c34d2e7c` (earlier 13/13
  at `fc08c41`); public HTTPS install/Open/live look/Remove + recovery verified
  in an isolated RustyFiles copy.
- Verification performed by the agent with real windows: visual captures of
  light/dark/Black/Russian/scaling/menus/dialogs; live look changes with text
  preserved; real materials (Mica, Mica Alt, Acrylic, HyperGlass) and fallback
  transitions; real isolated RustyFiles install/open/theme/accent/text
  size/material live sync/remove/update simulation; forced-remove recovery; and
  the public HTTPS run (see above). The recovery status-bar warnings and inline
  dialog error visuals, the interactive lifecycle flow and the real-process E2E
  script are recorded separately in `docs/PROJECT_STATUS.md`.
- Not covered automatically: headless GPUI UI tests, physical keyboard/clipboard
  automation, DPI 125/150% manual display checks, version-to-version update via
  a second public release, full interactive lifecycle flow, forced GPU
  failure/old-Windows runtime fallback, ARM64, and the live file-dialog matrix
  (hook ON/OFF, RustyFiles running/not, picker file selection) which is done
  through manual/automated screen checks rather than `cargo test`.

## Known limits (0.1.0 released; unreleased 0.2.0 changes noted)

- Single window/document; no tabs, find/replace, line numbers, or recent files
  (0.1.0 is listed in RustyFiles; the 0.2.0 dialog/save-safety work is in
  progress in the working tree, these features are still planned and not
  implemented).
- UTF-8 only; 16 MiB read cap; whole document in memory. Saves are not capped
  at 16 MiB (refusing Save could block saving an open document and risk loss;
  a streaming/raised-limit feature is separate).
- Saving (unreleased 0.2.0 working tree): symbolic links and junctions are
  resolved and their target is updated; existing Windows targets use
  `ReplaceFileW`, which locally verified preservation of creation time, DACL,
  ADS and hidden attributes. Hard links are broken by `ReplaceFileW` (other
  hard-link names keep the old content). EFS/encryption/compression/owner/SACL
  preservation is not claimed or tested; EFS detection is not implemented.
  Read-only targets (including targets behind a link) are refused. Resolution
  is repeated just before the replace, but a swap between the final re-check
  and `ReplaceFileW` remains a best-effort race (no handle-relative NT API).
  `same_file_path` compares existing paths by exact canonical final path
  (on-disk case and long name instead of an 8.3 alias; distinct files in
  case-sensitive folders stay distinct), treats differing existence as
  different, and uses an ASCII-case-insensitive fallback only when both paths
  are missing or cannot be canonicalized (best-effort for those cases). 8
  file-symlink regression tests are in the suite but skipped on the non-admin
  development machine (error 1314); junction/hard-link/`ReplaceFileW` metadata
  tests ran locally. The `Replace*` messages show the temp path without the
  `\\?\` prefix. The 0.1.0 release itself still used rename (replaced links and
  lost these attributes).
- File dialogs (unreleased 0.2.0 working tree): Open/Save As use COM
  `IFileOpenDialog`/`IFileSaveDialog`. RustyFiles' own picker appears only when
  the user's per-user RustyFiles integration hook is enabled (not a documented
  add-on API); otherwise the modern Windows dialog is shown. Live checks
  covered hook ON/OFF, English/Russian, Save As/overwrite, modality and Escape;
  not yet tested live: RustyFiles not running (picker-only `--pick`), choosing
  an existing file through the RustyFiles picker (automated click did not
  select; manual), the real isolated test stand and full lifecycle. At startup
  rustypad clears `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE` and
  `RUSTYFILES_MULTI_INSTANCE` from its own environment so the picker reaches
  the normal RustyFiles session (`RUSTYFILES_LOOK` untouched). The 0.1.0
  release used legacy `comdlg32` dialogs, which the hook did not intercept.
- Orphaned sibling save temp files (`.name.rustypad-<pid>-<attempt>.tmp`) can
  remain after a crash before rename; they may hold the newest bytes. They are
  also kept deliberately on `ReplaceFileW` errors 1175/1176/1177 because the
  message points the user to that file. They are left in place rather than
  auto-deleted; recovery snapshots are the primary protection.
- External file changes detected on save, not watched continuously.
- Save As relies on Windows' overwrite prompt for existing chosen paths.
- Recovery: up to ~900 ms of typing after a pause, or up to ~2 s during
  continuous typing, can be lost on forced termination (the 2 s watchdog is
  armed only on the first change of a typing streak). Periodic timer writes do
  not call `sync_all` (weaker power-loss durability than document save; forced
  process termination is safe); restore handoff and pre-prompt flushes use
  `sync_all`. Writes serialise and write the whole document JSON synchronously
  on the UI thread (large 16 MiB documents may cause jank; not benchmarked).
  PID reuse, exit code 259 or access denied are treated as alive (snapshot not
  offered, never overwritten). Partial or invalid dead-owner temp files are
  preserved indefinitely. A persistent snapshot delete failure can leave a
  stale copy offered later (warning shown); a restore handoff write failure
  blocks restore until fixed (source kept); a startup cleanup failure warning
  lasts until the next start.
- No code signing; unsigned binaries. Public release `v0.1.0` exists (built and
  attached by GitHub Actions from tag `v0.1.0` = `31ceda6`; post-tag commits on
  local `main` — `0635357`, `073a5c4`, `2f50c1d`, `d674dd6`, the uncommitted
  0.2.0 working tree and docs — are not in the release archive; at the 0.1.0
  release local `main` was 3 commits ahead of `origin`, now `d674dd6` is 4
  ahead, not pushed).
  `rustypad` 0.1.0 is listed in upstream `addons.json` as a community add-on
  marked `experimental`: PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) merged
  2026-12-27T21:05:44Z (merge commit `c4f5c954`; maintainer commit `471d0a4c`
  reformatted spacing/apostrophes only; 24th of 25 entries at verified `main`
  `b7be8850`, last `dockplay`).
- ARM64 not built/verified; only x64 packaged.
- HyperGlass stays `Starting` while the window is hidden, minimised, or fully
  covered (rf-glass design); it starts once visible and falls back if it fails.
- Upstream `rf-app` catalog tests passed with the final regenerated
  public-release entry at `f93bce69` and `c34d2e7c` (13/13 each,
  `who_made_an_addon` 1/1 each; earlier 13/13 at `fc08c41`); the entry was
  merged via PR #7018 and upstream `main` at `b7be8850` now has 25 entries. The
  tests are generic catalog/list/search/logo/locale checks and do not assert
  rustypad-specific URL/SHA-256/size (those come from release verification and
  `prepare-addon-entry.ps1`). For the next update, replace the existing entry
  (the script currently appends) and rerun these tests.
- Real version-to-version update through a second public release is untested
  (only a local same-bytes 0.1.0→0.1.1 manifest simulation exists); planned to
  test with the next release (0.2.0).
- The RustyFiles contract has no generic add-on "open this selected file" API;
  Settings → File types can pass a path, but stores versioned absolute paths.
  RustyFiles' own Open/Save picker is likewise not a documented add-on API (see
  "File dialogs" above); its COM hook is available to apps using
  `IFileOpenDialog`/`IFileSaveDialog`.
