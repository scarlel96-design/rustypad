# RustyFiles integration research and contract

This document records what the RustyFiles desktop ecosystem actually supports
for add-ons and how rustypad integrates with it, based on upstream source code
rather than assumptions. rustypad is an independent MIT project and does not
claim partnership with or endorsement by the RustyFiles author.

## 1. Upstream revision studied

- Repository: <https://github.com/gelenmedya/rustyfiles>
- Branch `main`, commit **`d8a815dac73a374ae00fd76a747cae0e1d870ca8`**
  (2026-12-27 04:08:44 +03:00, "The first letter of a menu row's name marks it
  when no row has that key"), shallow clone studied for this adaptation.
- Later fresh checks (2026-12-27): `main` reached
  `9a1166957b35c23dea776cad9b525fff773bba34` (29 commits ahead), then
  `11c2033d1ac856f548b64429a601d7ed9e0a987b` (21 more commits, 50 ahead of the
  audited baseline), then `fc08c41c8be38840b4b6d126bbd736be5b518769`
  (2026-12-27T15:08:20Z; 577 commits ahead of `11c2033`, 627 ahead of the
  pinned `d8a815d`). At `fc08c41`: `docs/addons.md` changed once since
  `c870ec2b` — commit `52ab3c6c` (2026-12-27T05:35:46Z) adds the optional
  `locales` map (localized `summary`/`description`/`usage`, missing fields fall
  back to English); rules 1–7 and entry requirements unchanged; `addons.json`
  at `fc08c41` had 21 entries, last `obriva`; `crates/rf-glass/src/engine.rs`
  changed +63/-7 (commits `b9a34a3d`, `4f77a19a`, `ff20b630`: Windows 10/Dock
  glass internals, no public API change); `rf-gpui` pin unchanged. The
  `look.json` v1 contract, catalog schema and install/remove/update contract
  were unchanged; no mandatory adaptation for rustypad 0.1.0.
- Catalog verification follow-up (same day): upstream `main` advanced to
  `f93bce69c831abe3babf22aa9fc613f9701aeb69` and then
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c`. Upstream `addons.json` was
  unchanged between those two commits (87,291 B, SHA-256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`,
  23 entries, last `rusty-rdc`; new since `fc08c41`: `mrpicker`, `rusty-rdc`).
  The 10 non-catalog files changed at `c34d2e7c` were in `rf-app`
  (archive_view/folder_view/image_cache/preview), `rf-linux` (devices/platform),
  `rf-ui` (input/layout & size) and `rf-win` (winkey fakes/service); they were
  not audited in detail and no full docs/upstream re-audit was repeated after
  `fc08c41`. See `docs/UPSTREAM_TRACKING.md` for the verified tracking record.
- **Fresh check after acceptance (2026-12-27 21:25–21:33 UTC):** upstream `main`
  is `b7be8850e69ed6e1def58d20178dfd16e7b3a38d` (2026-12-27T21:26:12Z; 187
  commits ahead of `fc08c41`). `docs/addons.md` is unchanged since
  `52ab3c6c` (confirms the VirusTotal requirement at lines 36–38, update =
  newer version + new files at ~line 155, PR title style example at ~line 166:
  "MyAddon in the add-on list is 0.2.0"). `addons.json` has **25 entries**:
  `rustypad` 24th (0.1.0, community, `experimental: true`), last `dockplay`
  (PR #6876). PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) ("Add rustypad to
  the add-on catalog") was merged by `gelenmedya` on 2026-12-27T21:05:44Z
  (merge commit `c4f5c9542496a844658bcefc757f35142ab2d3de`; head `f7e915ac`;
  only `addons.json`, +27/-0). Maintainer commit `471d0a4c` reformatted only
  whitespace (6→2 spaces) and wrote `'` instead of `\u0027`; parsed JSON of the
  entry equals the generated entry (key order identical). Contract paths are
  unchanged since `fc08c41` (`addons_page.rs` only has a 3-line hypersnip
  settings-search fix); no dialog env var or API was added. Releases unchanged
  (`v1.3.4` stable, `v1.3.5-beta.2` prerelease); `rf-gpui` pin unchanged.
  Installed main RustyFiles was observed as `1.3.5-nightly.20261227.ga6a400d`.
- Workspace version in `Cargo.toml`: `1.3.5-beta.2`; license MIT, Copyright (c)
  2026 Özer Güzel (gelenmedya).
- Primary upstream references at that commit:
  - Authoring contract: `docs/addons.md`
  - Catalog: `addons.json`
  - Look writer: `crates/rf-app/src/addon_look.rs`
  - Add-on store/launcher: `crates/rf-app/src/addons_page.rs`
  - Install/update/remove/download: `crates/rf-app/src/addons.rs`
  - Folder process lookup/termination: `crates/rf-win/src/folder_procs.rs`
  - Settings/backdrop/looks: `crates/rf-app/src/settings.rs`,
    `crates/rf-app/src/theme.rs`, `crates/rf-app/src/themes.rs`
  - HyperGlass engine: `crates/rf-glass/src/lib.rs` (crate `rf-glass`)
- Compatible add-ons and fork studied (shallow clones):
  - HyperTask `66d7b9a` (`src/glass.rs`, `src/app.rs`, `Cargo.toml`): uses
    `rf-glass` via git rev, keeps Mica while Starting, transparent on Running,
    frozen-while-behind setting, HyperGlass sliders.
  - RustyWallpaper `1ae569a` (`src/look_file.rs`, `src/glass.rs`): full
    `look.json` reader, `resolve_path`, `legacy_look`, `rf_glass::set_look`,
    `set_flat_maximized(true)`, `set_freezable`.
  - RustyGroups `1ad54fa` (`src/look.rs`): `look.json` polling with
    `(modified, len)` stamp, material names, `#RRGGBB`/`#RRGGBBAA`, wash formula.
  - RustyNotes `73d54b1` (`Cargo.toml`, `src/look.rs`): `rf-glass` git rev plus
    `gpui`/`gpui_platform` from `gelenmedya/rf-gpui`.
  - `gelenmedya/rf-gpui` `99997d0` (`FORK.md`): documents the required GPUI
    change "A window's content is its topmost composition target" and Acrylic
    as `DWMSBT_TRANSIENTWINDOW`.
- The installed test copy on this machine reports version
  `1.3.5-nightly.20261225.g71619f2`; it was used only in an isolated copy with
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_ADDONS_MANIFEST` and
  `RUSTYFILES_MULTI_INSTANCE=1`.

## 2. Add-on package and lifecycle

- Add-ons are **separate executables**, never code loaded into RustyFiles.
- Package: one ZIP per architecture; `<id>.exe` at the top of the ZIP; other
  needed files beside it at the root. rustypad ships `rustypad.exe`, `README.md`,
  `LICENSE`, `THIRD_PARTY_NOTICES.md` at the root. No source, debug files,
  `target/`, logs, or settings are included.
- Install roots:
  - Installed RustyFiles: `%LOCALAPPDATA%\rustyfiles-addons\<id>\<version>\`
    with `<id>\installed.json` = `{"version":"0.1.0","exe":"rustypad.exe"}` and
    a `current` junction for installed copies.
  - Portable or `RUSTYFILES_CONFIG_DIR` copy: `<config dir>\addons\<id>\<version>\`.
- Updates: new version is downloaded, SHA-256 checked against the catalog
  manifest, unpacked in a staging folder, `installed.json` switched, and older
  version folders removed on a best-effort basis if not locked by a running
  process (`addons.rs:926-998`, `addons_page.rs:572-618` at `11c2033`; contract
  unchanged at `fc08c41`). The Update path does **not** stop or kill a running
  old generic add-on process (`install_blocking` only special-cases
  `hyperdrive`/`hyperdownload`/`hypersnip`; e.g. an open rustypad 0.1.0 window
  keeps its old folder until closed). rustypad's settings and recovery live
  outside the add-on folder, so updates preserve them.
- Remove: RustyFiles optionally runs the catalog `uninstall` argument (up to
  120 s; only when the field starts with `--`), waits up to ~3 s polling
  `running_in` for processes running from the add-on folder (no close request
  or `WM_CLOSE` is sent; `addons_page.rs:786-858` at `11c2033`), then
  `folder_procs::end_in` calls `TerminateProcess(handle, 1)`
  (`folder_procs.rs:43-61`), and `addons::remove` deletes the add-on folder
  only. It does not delete data elsewhere. rustypad changes nothing outside its
  own settings/recovery, so **no `uninstall` argument is needed**; because
  Remove force-terminates a running rustypad with unsaved text, the recovery
  snapshot in `%LOCALAPPDATA%\rustypad\recovery` (or the isolated config's
  `recovery` folder) survives and is offered on the next start of rustypad.
  The public HTTPS Remove run observed: the window was gone in ~5 s and the UI
  returned to `Install`; two runtime-locked files (`rustypad.exe`,
  `THIRD_PARTY_NOTICES.md`) remained in the add-on folder on disk right after
  Remove because the process was still exiting — an upstream timing nuance,
  not a data-safety issue (no user documents involved).
- Other changes at `fc08c41` since `11c2033`: optional `locales` support in
  `addons.rs`/`addons_page.rs` (rustypad entry does not use it),
  `remove_start_entries()` cleanup when RustyFiles itself is uninstalled (not
  rustypad's uninstall), off-UI-thread install/extension/browser-check caching,
  card state and locale display. Launch contract unchanged: Open starts
  `<id>.exe --theme <system|light|dark|black> --lang <code>` and sets
  `RUSTYFILES_LOOK` to the full path of `<add-ons folder>\look.json`; Open
  passes no file path.
- Launch contract: Open starts `<id>.exe --theme <system|light|dark|black>
  --lang <code>` and sets `RUSTYFILES_LOOK` to the full path of
  `<add-ons folder>\look.json`. Unknown extra arguments must be accepted
  quietly. Open passes no file path.
- **Listing and next updates:** rustypad 0.1.0 is listed in upstream
  `addons.json` as a community add-on marked `experimental` (like every new
  community add-on). For a later version the existing `rustypad` entry must be
  updated in place (new `version`, release URL, SHA-256 and size — never append
  a duplicate), and the PR must include a new VirusTotal scan link for the new
  ZIP, with a PR title in the `docs/addons.md` style (e.g. "rustypad in the
  add-on list is 0.2.0"). `scripts/prepare-addon-entry.ps1` currently appends a
  new entry and needs a replace-existing-entry mode before the next update.

## 3. Launch and file-open paths

- **From the add-on card (Open):** rustypad receives `--theme`, `--lang`, and
  `RUSTYFILES_LOOK`; it starts with an empty document and follows the look.
- **Standalone:** no arguments/env → rustypad checks `<add-ons folder>\look.json`
  two folders above its program folder; if absent, uses Windows system theme and
  Solid material. Document paths can be passed as one positional argument or
  `--open <path>`; `--` ends flag parsing.
- **File types rule in RustyFiles:** Settings → File types ("Programs by file
  type") stores absolute program paths per extension and starts the chosen
  program with the quoted file path as one argument (`openrules::file_argument`)
  without `--theme`/`--lang`/`RUSTYFILES_LOOK`. rustypad accepts that path.
  Because RustyFiles stores a versioned path
  (`...\rustypad\<version>\rustypad.exe`), an add-on update changes it; there is
  no stable "current launcher" contract for rules at the audited revision.
  RustyFiles had no generic add-on API to pass the currently selected file when
  an add-on is opened from the store; this is an upstream limitation, not a
  catalog blocker per `docs/addons.md`.
- No context-menu integration is invented; rustypad does not modify registry
  associations, Windows "Open with", or RustyFiles settings.

### 3.1 RustyFiles' own Open/Save picker and rustypad file dialogs (research 2026-12-27/28)

Owner-reported gap: Ctrl+O / Ctrl+Shift+S in rustypad 0.1.0 show the standard
Windows Explorer-style dialog, not the RustyFiles picker (a RustyFiles window
with tabs, file list, preview, "File name" box, filter and Select/Cancel).

Upstream facts verified in source:

- That UI is RustyFiles' own "Open / Save dialog of other apps" in
  `crates/rf-app/src/picker.rs`: a normal RustyFiles Workspace window with tabs,
  file list, preview and a bottom file-name box, filter and
  Select/Save/Cancel buttons.
- Mechanism: `crates/rf-dialog` builds `rustyfiles_dialog.dll`, registered
  per-user (HKCU) as a COM server for `FileOpenDialog`
  `{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}` and `FileSaveDialog`
  `{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}` (`crates/rf-win/src/dialog_reg.rs`,
  `crates/rf-dialog/src/lib.rs`, `ipc.rs`, `proto.rs`). The DLL implements
  `IFileOpenDialog`/`IFileSaveDialog` wrappers and on `Show()` sends JSON over a
  named pipe to `rustyfiles.exe --pick <pipe>`. The setting "rustyfiles in Open
  / Save dialogs" is on by default for fresh installs (`set_file_dialogs`).
  Bypasses exist for some built-in apps, a user list, the environment variable
  `RUSTYFILES_WINDOWS_DIALOG=1`, and 32-bit/elevated apps. A stable copy lives
  under `%LOCALAPPDATA%\rustyfiles-dialog\` with a `rustyfiles-exe.txt`
  sidecar.
- **This is not a documented add-on API.** `docs/addons.md` has no dialog/IPC
  contract; add-ons get only `--theme`, `--lang` and `RUSTYFILES_LOOK`. It
  works automatically, however, for any app that uses the modern COM common
  dialogs `IFileOpenDialog`/`IFileSaveDialog` (for example through the `windows`
  crate or GPUI's `cx.prompt_for_paths`/`prompt_for_new_path`;
  `gpui_platform_windows` 0.3.0 uses those COM classes).
- rustypad 0.1.0 (`src/file_dialog.rs`) uses the legacy
  `GetOpenFileNameW`/`GetSaveFileNameW` (`comdlg32`, `windows` crate
  `Win32::UI::Controls::Dialogs`), which the hook does **not** intercept — hence
  the standard Windows dialog. Other community add-ons that use GPUI
  `prompt_for_paths`/`prompt_for_new_path` get the RustyFiles picker (RustyNotes
  `nilcasane/rustynotes`, whose README notes it; Quick Share
  `ilryz/rfquickshare` uses `cx.prompt_for_paths`). RustyNotes clears
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE` and
  `RUSTYFILES_MULTI_INSTANCE` in its own process so the spawned picker reaches
  the normal RustyFiles session — relevant for isolated test stands.
- Open upstream PRs #7013 "Open and Save windows go along…" (and #6991/#7010)
  are **not merged**; they are about steering the standard Windows dialog's
  folder, not replacing it, and are not an add-on API.

**Planned 0.2.0 fix (not implemented):** switch `src/file_dialog.rs` to COM
`IFileOpenDialog`/`IFileSaveDialog` (STA thread, owner HWND, localized
title/filter, initial name/folder, overwrite prompt; likely
`Win32_UI_Shell_Common` feature; no new dependencies). RustyFiles' picker then
appears when the user's RustyFiles integration is enabled, and the modern
Windows dialog otherwise. Needs interactive verification: hook ON/OFF,
RustyFiles running/not running, isolated-stand env caveat, Russian UI, and an
isolated RustyFiles stand check. An earlier rustypad note claiming `IFileDialog`
was blocked on the development Windows 11 build / before creating a window is
likely a test-harness artifact (the picker opens in a separate RustyFiles
process) and is to be re-verified; it is no longer treated as a hard blocker.

## 4. `look.json` contract implemented

Path resolution: `RUSTYFILES_LOOK` if set/non-empty, else two folders above the
program folder (`<add-ons folder>\look.json`). The file is written whole and
atomically replaced by RustyFiles, so rustypad uses a byte-comparing polling
watcher (500 ms) rather than holding a handle.

Schema version 1 fields read by rustypad:

| Field | Type / values | rustypad behaviour |
| --- | --- | --- |
| `version` | integer; layout version | Only 1 accepted; missing treated as 1; other versions ignored (keep last good) |
| `theme` | `light`, `dark`, `black` | Concrete theme on screen; unknown ignored |
| `theme_setting` | `system`, `light`, `dark`, `black` | Fallback when `theme` is absent; `system` resolves against Windows |
| `language` | language code (`en`, `tr`, `de`, `ru`, …) | Supported `en`/`ru` selected, others fall back to English |
| `accent` | `#RRGGBB` or `#RRGGBBAA` | Overrides palette accent |
| `font` | family string | Requested UI family if installed; fallback Segoe UI Variable Text / Segoe UI / system; editor keeps mono |
| `text_percent` | 75..125 (RustyFiles offers 87, 93, 100, 112, 125) | Scales UI and editor text and related dimensions; sanitized to 75..125 |
| `material` | `mica`, `mica_alt`, `acrylic`, `solid`, `glass` | Real DWM material / HyperGlass; rules below |
| `glass` | object with `frost`, `tint`, `refraction`, `saturation`, `surface` 0..100, or `null` | Applied only with `material: "glass"`; each value clamped 0..100 with per-field defaults |
| `colors` | 16 semantic hex colours: `window`, `sidebar`, `content`, `card`, `text`, `text_secondary`, `text_tertiary`, `border`, `divider`, `accent`, `accent_text`, `hover`, `pressed`, `selection`, `danger` | Each valid entry overrides the theme default; `#RRGGBBAA` alpha kept over materials and composited over opaque ground for Solid/Black |

Unknown fields are ignored; invalid individual optional values are ignored;
malformed JSON, empty files, missing files and future versions never crash and
keep the last valid applied look. When the resolved appearance is unchanged no
repaint or material work occurs.

### Material rules

- **Black** theme: always opaque pure black, Solid, no glass/material.
- **Mica (2), Mica Alt (4), Acrylic (3)**: Windows 11 22H2+ (build 22621 or
  later; unknown build 0 treated as capable and verified by DWM call). Below
  that, Safe fallback Solid. DWM `DWMWA_USE_IMMERSIVE_DARK_MODE` follows the
  resolved theme so light Mica/Acrylic use the light tint.
- **HyperGlass (`glass`)**: `rf-glass` crate from RustyFiles pinned at rev
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8`. While starting, Mica is kept
  (Solid where Mica unavailable). When `Running`, DWM backdrop is cleared and
  GPUI background becomes `Transparent`; palette applies RustyFiles'
  `glass_washes(dark, surface)` to window/content backgrounds. On attach
  failure or later `Failed`, glass is detached and Acrylic is applied (Solid
  where Acrylic unavailable).
- `rf_glass::set_look` receives `frost`, `tint`, `refraction`, `saturation`;
  `surface` controls the app's own wash strength (0..100); `set_flat_maximized(true)`;
  `set_freezable(hwnd, true)`; `set_freeze_when_behind(false)`.
- GPUI compatibility: `vendor/gpui_renderer_d3d11` is official 0.3.0 with
  `CreateTargetForHwnd(hwnd, true)` instead of `false`, matching `rf-gpui`.
  Without it rf-glass fails with `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED`.

## 5. Appearance priority

1. Explicit local override in `%APPDATA%\rustypad\settings.json`
   (`appearance: "local"`, selected local `theme`); replaces theme palette and
   material with Solid; typography and language still follow `look.json`.
2. RustyFiles `look.json` when present and valid ("Follow RustyFiles" default).
3. Command-line `--theme` / `--lang` when no usable look file applies.
4. Windows system light/dark, accent and UI language.
5. Built-in safe defaults matching RustyFiles palettes.

Old 0.1.0 settings containing only `theme` do not switch appearance to Local;
"Follow RustyFiles" remains the default and can always be reselected from
Settings menu after a local override. rustypad never writes `look.json`.

## 6. Settings, data and security audit

- Settings: `%APPDATA%\rustypad\settings.json` (`appearance`, `theme`,
  `word_wrap`); legacy `%APPDATA%\RustyPad\settings.json` read fallback only.
- Recovery: `%LOCALAPPDATA%\rustypad\recovery\recovery-<pid>-<stamp>.json`
  (contains unsaved document text only while modified; snapshot v1 fields
  `version`, `pid`, `stamp`, `saved_at_ms`, `original_path`, `encoding`,
  `line_ending`, `text`). Atomic temp+rename writes; 900 ms trailing debounce
  plus a 2 s max-interval watchdog while typing; synchronous `sync_all` flush
  before every unsaved prompt; restore handoff writes+flushes the restored
  document's new snapshot before checked-removal of the offered source; only
  exact-identity record(s) are ever removed (never folder-wide deletion), so
  multiple processes share the folder safely; startup salvages/cleans complete
  dead-owner canonical `.json.tmp` files only; corrupt/future/mismatched/
  non-canonical/unrelated files are preserved. Cleared on save/clean close.
  `RUSTYPAD_CONFIG_DIR` redirects both settings and recovery for tests.
- Filesystem operations: reads the opened document, settings, look.json,
  recovery snapshots, Windows accent registry value (read-only), writes settings,
  recovery snapshots, atomic save temp file + target rename. Nothing is written
  inside the add-on folder; no files outside these locations are modified.
- Registry: read-only DWM accent and Windows build number (`HKLM` CurrentVersion),
  and read-only UI language API. No registry writes, no autostart entries, no
  scheduled tasks, no services, no file associations, no admin requests.
- Network: **none** in rustypad (no HTTP client dependency, no updater, no
  telemetry). RustyFiles itself handles catalog/download/updates.
- Other processes: none started/modified by rustypad (native file dialogs run
  in-process on an STA thread; `rf-glass` attaches to its own window only).
- Uninstall argument: not needed and not implemented because rustypad changes
  nothing outside its own settings/recovery; `docs/addons.md` only asks for
  `uninstall` when something outside its own folder/settings is changed.

### Save safety follow-up (maintainer request, planned 0.2.0, not implemented)

- Current 0.1.0 `write_text_file` writes a sibling temp file (`create_new`,
  `write_all`, `sync_all`) then `fs::rename(&temp_path, path)`. On Windows this
  replaces a symbolic link itself (the target keeps its old content) and loses
  hand-set permissions, NTFS ACLs/DACL, hidden attribute, ADS and creation time.
  External-change/read-only checks use `symlink_metadata` (link, not target);
  reading follows links. Verified in a temp experiment: `ReplaceFileW`
  preserves DACL/ADS/hidden/creation time.
- Maintainer request (PR #7018): resolve the link first and use `ReplaceFileW`
  for an existing file; the owner committed to addressing this in the next
  release with regression tests.
- Planning facts: `windows` crate 0.62.2 `ReplaceFileW` signature verified;
  `Win32_Storage_FileSystem` is currently enabled only transitively (add it
  explicitly for `ReplaceFileW`; no `Cargo.lock` change); `ReplaceFileW`
  preserves by default, destination must exist (error 2 otherwise), read-only
  target errors 5, errors 1175/1176/1177 need explicit handling;
  `REPLACEFILE_WRITE_THROUGH` is documented as unsupported. Resolution via
  `fs::canonicalize` (follows chains, returns a `\\?\` path, fails on dangling
  links) or handle APIs; a dangling-link policy is needed; keep the user-visible
  logical path; verify external-change/read-only checks against the resolved
  target; regression tests for symlink target update, preserved
  permissions/ACLs, read-only and dangling links.

## 7. Packaging, CI and catalog

- Official package name: `rustypad-0.1.0-x64.zip`; ZIP root contains
  `rustypad.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`.
- Local `scripts/package.ps1` builds the same ZIP for testing and writes
  `package-manifest.json` with `origin: local-build`. Local hashes are never used
  in the catalog.
- `.github/workflows/release.yml` runs on `push` tags `v*.*.*` only and is
  split into two jobs: `build` (`contents: read`, no persisted checkout
  credentials) validates tag == `Cargo.toml` version, checked-out commit,
  remote tag and compare API `GITHUB_SHA...main` (`ahead`/`identical`), runs
  fmt/check/clippy/tests/audit (pinned `cargo-audit` 0.23.0), builds/verifies
  the package, checks `Cargo.lock` unchanged (tracked/diff/status/SHA-256),
  writes `release-metadata.json` (`origin: github-actions`, repository, tag,
  version, commit, run_url, package file/size/sha256) and uploads a 5-file
  `rustypad-release-bundle` artifact; `publish` (only `contents: write`, no
  checkout) verifies the downloaded bundle locally without a token, creates and
  verifies a draft, publishes it (`gh release edit --draft=false`) and
  re-verifies the four assets (ZIP, `.sha256`, `rustypad-256.png`,
  `release-metadata.json`) as `github-actions[bot]`. Publishing is idempotent
  for an already published matching release and fail-closed on mismatch; full
  workflow rerun after publish rebuilds the ZIP with a new hash and fails
  closed; tags/releases are never deleted. Push to `main` never publishes.
  Four vetted official actions are SHA-pinned (checked 2026-12-27).
- Public release `v0.1.0` was built and attached by GitHub Actions on the
  clean-history repo (`thebefast6239/rustypad`, 3 commits; Release run
  `52125424062`, `build` + `publish` both success, 4 assets by
  `github-actions[bot]`: `rustypad-0.1.0-x64.zip` 6,528,740 bytes SHA-256
  `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`,
  `.sha256`, `rustypad-256.png`, `release-metadata.json`).
- Catalog entry generation (`scripts/prepare-addon-entry.ps1`) requires the
  public release, verifies author/uploader `github-actions[bot]`, asset URLs,
  CI metadata, downloaded ZIP size and SHA-256, `.sha256` file, ZIP shape
  (exactly the four expected root names, `rustypad.exe` MZ header) and 256×256
  icon; then writes `dist\addons-entry.json`, `dist\addons.patch` and
  `dist\addons.json.new`. It currently **appends** the rustypad entry and
  verifies existing entries are unchanged when parsed (and the generated patch
  contains only added lines); for the next version it must be updated with a
  replace-existing-entry mode so no duplicate `rustypad` entry is appended. The
  script is Windows PowerShell 5.1 + `core.autocrlf=true` safe (uses
  `git -c core.autocrlf=false`, relaxes EAP around native git calls and checks
  `$LASTEXITCODE` explicitly; fix `0635357`) and generates single backslashes
  in `description`/`usage` paths (`%APPDATA%\rustypad`,
  `%LOCALAPPDATA%\rustypad`, `%APPDATA%\rustypad\settings.json` parsed values;
  raw JSON normal `\\` escapes; fix `073a5c4`). Final plain invocation exit 0
  against the public release produced deterministic artifacts (gitignored, not
  committed): `dist\addons-entry.json` 2,699 B (SHA-256
  `f13bddbcd1a7f473571539ddb33a8fff1da22211994b07f89765ae621a183e1f`),
  `dist\addons.patch` 3,165 B (SHA-256
  `ac9c4f8ae346d64496a8d245d79a4e0f60683547397e89df5bee605d5c9ac235`; 38 lines,
  hunk `@@ -789,6 +789,33 @@`, 27 added data lines, 0 removed) and
  `dist\addons.json.new` 90,073 B (SHA-256
  `b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06`; 24
  entries: 23 upstream unchanged + `rustypad` appended last). Against upstream
  `addons.json` at `f93bce69` (23 entries, 87,291 B, SHA-256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`, last
  `rusty-rdc`; unchanged at `c34d2e7c`) the patch appends rustypad as entry 24
  after `rusty-rdc`; `git apply --check` + `git apply` in temp clones exit 0 and
  the result is byte-identical to `dist\addons.json.new` at both commits, old
  23 entries unchanged. That patch was submitted as PR #7018 and merged
  2026-12-27T21:05:44Z; maintainer commit `471d0a4c` reformatted the entry
  (whitespace/apostrophes only; parsed JSON identical). Verified upstream state
  after merge: `b7be8850`, 25 entries, rustypad 24th, last `dockplay`. For the
  next version: re-fetch current upstream `main`, update the existing entry
  (version, release URL, SHA-256, size), include a new VirusTotal scan link in
  the PR, use the `docs/addons.md` PR title style, and rerun catalog tests. The
  files in `docs/addons-entry.template.json` and
  `docs/upstream-addons.patch.template` remain only because `addon-check.ps1`
  requires them; they are historical / illustrative placeholders, not
  submittable, and the patch template no longer applies to current upstream
  `main`.
- Upstream `cargo test -p rf-app --lib addons_page --locked` was run with the
  FINAL regenerated artifacts before the merge in temp shallow clones at
  `f93bce69c831abe3babf22aa9fc613f9701aeb69` and
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c` (only `addons.json` changed,
  bytes = `dist\addons.json.new`): exit 0 at both — **13 passed, 0 failed,
  0 ignored** (2889 filtered out at `f93bce69`, compile 10m45s; 2892 at
  `c34d2e7c`); supplementary `cargo test -p rf-app --lib who_made_an_addon
  --locked` 1 passed at both; warnings were pre-existing upstream only. Earlier
  at `fc08c41` with the previous wording revision: 13/13 (2879 filtered out;
  historical). These are generic catalog/list/search/logo/locale checks; they
  do not assert rustypad-specific URL/SHA-256/size (covered by release
  verification and the prepare script). The entry is now in upstream `main`;
  rerun the catalog test for the next updated entry. `docs/ADDON_SUBMISSION.md`
  is kept as the historical 0.1.0 PR record.

## 8. Isolated local integration test

`test-addon.bat` (`scripts/test-addon.ps1`) prepares `dist\test-addon`:

- Copies the installed RustyFiles `current` folder (or chosen `-RustyFilesExe`)
  into `dist\test-addon\rustyfiles-copy` so the main install is untouched.
- Creates an empty isolated config `dist\test-addon\rustyfiles-config` and a
  rustypad config `dist\test-addon\rustypad-config`.
- Writes a local `addons.json` manifest containing one `rustypad` entry whose
  `files.x64.url` is the local ZIP path and whose SHA-256 and size are computed
  from the local ZIP, with no remote icon/screenshot URLs (no network needed).
- Launches the copied RustyFiles with `RUSTYFILES_CONFIG_DIR`,
  `RUSTYFILES_ADDONS_MANIFEST`, `RUSTYFILES_MULTI_INSTANCE=1` and
  `RUSTYPAD_CONFIG_DIR` set. Because RustyFiles starts rustypad as its child,
  spawned rustypad inherits `RUSTYPAD_CONFIG_DIR` too, keeping settings and
  recovery isolated.
- The default local manifest uses a local file path in the manifest instead of a
  public HTTPS release asset; it verifies the real installer UI, SHA-256/size
  checks, launch, live look sync, removal and recovery. With `-SkipPackage
  -PublicEntry dist\addons-entry.json` the same isolated stand uses the real
  public HTTPS release URL/SHA-256/size from the entry.

Real isolated verification performed on this machine (details in
`docs/PROJECT_STATUS.md` and `docs/ADDON_COMPLIANCE.md`): local-manifest install
via real RustyFiles add-on store copy, Open with `--theme/--lang` and
`RUSTYFILES_LOOK`, live theme Light/Dark/Black, accent, text size and material
(Solid/HyperGlass) changes, Remove ending a running rustypad with unsaved text,
recovery restore after Remove, and a simulated 0.1.0→0.1.1 local update via
manifest refresh. **Public HTTPS verification (2026-12-27):** using
`scripts\test-addon.ps1 -SkipPackage -PublicEntry dist\addons-entry.json` and
an isolated copy of installed RustyFiles `1.3.5-nightly.20261225.g71619f2`
under `dist\test-addon` (main RustyFiles untouched): real Settings → Add-ons
card (Community · thebefast6239, Experimental, Windows) → Install downloaded
the ZIP from the public HTTPS release, RustyFiles checked SHA-256 against the
entry and fetched the logo; installed exactly `rustypad.exe`, `README.md`,
`LICENSE`, `THIRD_PARTY_NOTICES.md`; `installed.json`
`{"version":"0.1.0","exe":"rustypad.exe"}`; card showed "Installed 0.1.0",
4 screenshots loaded, "v0.1.0 MIT 6.5 MB". Open launched the installed exe with
`--theme system --lang system` and `RUSTYFILES_LOOK`; dark `look.json` (theme
dark, material mica, accent `#4CC2FF`), English UI; typed
`Public HTTPS release check: unsaved text ✓` via `WM_CHAR` → title
`*Untitled - rustypad`, status Modified, recovery snapshot written (UTF-8 ✓
preserved). Modifying isolated `addons\look.json` dark/mica → light/solid →
dark/mica switched the running app live within ~1 s each time, preserving the
unsaved text. Remove while rustypad had unsaved text: RustyFiles waited and
terminated rustypad (window gone ~5 s), UI returned to `Install`, recovery
snapshot preserved outside the add-on folder; two runtime-locked files
(`rustypad.exe`, `THIRD_PARTY_NOTICES.md`) remained in the add-on folder on
disk right after Remove because the process was exiting (upstream nuance, not
a data-safety issue). Standalone relaunch with isolated `RUSTYPAD_CONFIG_DIR`
offered "Unsaved text recovered"; Enter/Restore restored the exact text as a
new modified untitled document; handoff wrote the new-PID snapshot then removed
the old source snapshot (single record). A real version-to-version update
through a second public release was **not** tested (only the earlier local
same-bytes 0.1.0→0.1.1 manifest simulation).

Additional local scripts (do not replace public HTTPS verification):

- `test-addon-lifecycle.bat` (`scripts/test-addon-lifecycle.ps1`): owner-guided
  semi-automated verifier strictly under `dist\test-addon` (isolated configs,
  single local manifest `dist\test-addon\addons.json`, local package zip plus a
  byte-identical `rustypad-0.1.1-x64.zip` copy for a local Update simulation;
  stops only processes under `dist\test-addon`; writes
  `dist\test-addon\lifecycle-report.json` with `origin: local-simulation`).
  Full interactive flow needs owner clicks (press Not Now/Escape on the kept
  standalone snapshot dialog during the update phase).
- `test-recovery-e2e.bat` (`scripts/test-recovery-e2e.ps1`): automated
  real-process recovery check using Win32 window messages in an isolated
  `%TEMP%\rustypad-recovery-e2e-<guid>` config; not part of `check.bat`/CI;
  passed 8/8 twice locally (`E2E_RECOVERY_OK`).
