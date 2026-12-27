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
- Later fresh check (2026-12-27): `main` reached
  `9a1166957b35c23dea776cad9b525fff773bba34` (29 commits ahead), then
  `11c2033d1ac856f548b64429a601d7ed9e0a987b` (21 more commits, 50 ahead of the
  audited baseline). Add-on rules, `look.json` v1 contract, catalog schema and
  install/remove/update contract were unchanged; unrelated changes included
  Dock/toast/menu work and an `rf-glass` Windows 10 re-show fix not in our
  pinned rev. At `11c2033` the Remove/Update code paths were re-read (see §2).
  See `docs/UPSTREAM_TRACKING.md` for the current verified tracking record.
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
  process (`addons.rs:926-998`, `addons_page.rs:572-618` at `11c2033`). The
  Update path does **not** stop or kill a running old generic add-on process
  (e.g. an open rustypad 0.1.0 window keeps its old folder until closed).
  rustypad's settings and recovery live outside the add-on folder, so updates
  preserve them.
- Remove: RustyFiles optionally runs the catalog `uninstall` argument (up to
  120 s; only when the field starts with `--`), waits up to ~3 s polling
  `running_in` for processes running from the add-on folder (no close request
  or `WM_CLOSE` is sent; `addons_page.rs:786-858`), then `folder_procs::end_in`
  calls `TerminateProcess(handle, 1)` (`folder_procs.rs:43-61`), and
  `addons::remove` deletes the add-on folder only. It does not delete data
  elsewhere. rustypad changes nothing outside its own settings/recovery, so
  **no `uninstall` argument is needed**; because Remove force-terminates a
  running rustypad with unsaved text, the recovery snapshot in
  `%LOCALAPPDATA%\rustypad\recovery` (or the isolated config's `recovery`
  folder) survives and is offered on the next start of rustypad.
- Launch contract: Open starts `<id>.exe --theme <system|light|dark|black>
  --lang <code>` and sets `RUSTYFILES_LOOK` to the full path of
  `<add-ons folder>\look.json`. Unknown extra arguments must be accepted
  quietly. Open passes no file path.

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
- Catalog entry generation (`scripts/prepare-addon-entry.ps1`) requires the
  public release, verifies author/uploader `github-actions[bot]`, asset URLs,
  CI metadata, downloaded ZIP size and SHA-256, `.sha256` file, ZIP shape and
  256×256 icon; then writes `dist\addons-entry.json`, `dist\addons.patch` and
  `dist\addons.json.new`. It appends only the rustypad entry and verifies existing
  entries are unchanged when parsed (and the generated patch contains only
  added lines).
- Upstream `cargo test -p rf-app --lib addons_page` passed with the template
  entry (11/11) but must be rerun with the final public-release entry; this
  remains an owner/public-release step (see `docs/ADDON_SUBMISSION.md`).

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
- Limit: this uses a local file path in the manifest instead of a public HTTPS
  release asset; it verifies the real installer UI, SHA-256/size checks, launch,
  live look sync, removal and recovery, but does not replace the final public
  HTTPS/CI provenance test.

Real isolated verification performed on this machine (details in
`docs/PROJECT_STATUS.md` and `docs/ADDON_COMPLIANCE.md`): install via real
RustyFiles add-on store copy, Open with `--theme/--lang` and `RUSTYFILES_LOOK`,
live theme Light/Dark/Black, accent, text size and material (Solid/HyperGlass)
changes, Remove ending a running rustypad with unsaved text, recovery restore
after Remove, and a simulated 0.1.0→0.1.1 local update via manifest refresh.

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
