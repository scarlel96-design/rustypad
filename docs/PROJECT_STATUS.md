# Project status

Last updated: 2026-12-28
Current version: **0.1.0** — public release `v0.1.0` published from the
clean-history public repository by GitHub Actions; **accepted and listed** in
the RustyFiles add-on catalog as a community add-on marked **experimental** (PR
[#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) merged
2026-12-27T21:05:44Z; entry reformatted by the maintainer in `471d0a4c` with
no semantic changes; 24th of 25 entries at verified upstream `main`
`b7be8850`).
Stage: Stages A, B and C complete for 0.1.0. 0.2.0 is **in progress in the
uncommitted working tree** (base HEAD `d674dd6`): the COM file-dialog work
(block A) and the symlink-aware/`ReplaceFileW` save safety (block B) are
implemented and locally verified; version bump, release, catalog update
tooling and the "Everyday comfort" features are not done yet — see "0.2.0 work
in progress" and "Post-acceptance status and 0.2.0 plan" below.

## 0.2.0 work in progress (2026-12-28; uncommitted working tree, base HEAD d674dd6)

All 0.1.0 release facts elsewhere in this file are historical and remain
unchanged: 0.1.0 was published and listed without these changes. This section
records the current uncommitted work; the version is still **0.1.0**.

- **Fresh upstream check (upstream-guardian, 2026-12-27 21:48–21:51 UTC).**
  `gelenmedya/rustyfiles` `main` was identical to
  `b7be8850e69ed6e1def58d20178dfd16e7b3a38d` (2026-12-27T21:26:12Z), zero
  commits since the 21:25–21:33 UTC baseline; `docs/addons.md` unchanged since
  `52ab3c6cf3e7badd11a17d3c54483bbd83ff5f72`; releases unchanged (`v1.3.4`
  stable, `v1.3.5-beta.2` prerelease); no add-on contract or dialog API
  changes; no mandatory adaptation. The hook behavior was re-confirmed in
  source. RustyNotes (`nilcasane/rustynotes` `main`
  `73d54b1088accca41f5e49a50deecf7e6ac27d46`) clears `RUSTYFILES_CONFIG_DIR`,
  `RUSTYFILES_INSTANCE` and `RUSTYFILES_MULTI_INSTANCE` in its own process
  before GPUI starts; rustypad now does the same once at startup in `app::run`
  (`file_dialog::use_default_picker_session`), leaving `RUSTYFILES_LOOK`
  untouched. Details in `docs/UPSTREAM_TRACKING.md`.
- **Block A — COM file dialogs (implemented).** `src/file_dialog.rs` now uses
  COM `IFileOpenDialog`/`IFileSaveDialog` on a dedicated STA thread with owner
  HWND, localized title/filters, `SetFolder` via
  `SHCreateItemFromParsingName` (the `\\?\` verbatim prefix is stripped because
  the shell parsing function rejects it), Save As initial filename, dialog
  options (`FOS_FORCEFILESYSTEM`, `FOS_FILEMUSTEXIST`/`FOS_PATHMUSTEXIST`,
  `FOS_NOCHANGEDIR`, `FOS_OVERWRITEPROMPT`, `FOS_NOREADONLYRETURN`), single
  result via `GetResult`/`GetDisplayName(SIGDN_FILESYSPATH)` +
  `CoTaskMemFree`; cancel or error returns `None`. `Cargo.toml` explicitly
  enables `Win32_UI_Shell_Common`, `Win32_Storage_FileSystem`, `Win32_Security`
  and `Win32_Security_Authorization` (the last two for the DACL test) and
  removed `Win32_UI_Controls_Dialogs`; `windows` 0.62.2 is unchanged,
  `Cargo.lock` is unchanged, no new dependencies. RustyFiles' picker appears
  when the user enabled its per-user integration hook; the modern standard
  Windows dialog appears otherwise. This is still **not a documented add-on
  API**.
- **Block A live verification (2026-12-28 local, isolated
  `RUSTYPAD_CONFIG_DIR`; evidence screenshots in ignored
  `.agent/reports/live-dialog-*.png`).** 8 scenarios passed: (1) hook ON Open
  EN, (2) hook ON Open RU, (3) hook ON Save As EN — the RustyFiles picker
  opened in the existing running RustyFiles session (new GPUI window in the
  RustyFiles PID); (4) hook OFF via `RUSTYFILES_WINDOWS_DIALOG=1` Save As EN,
  (5) hook OFF Open EN, (6) hook OFF Open RU — a standard modern Windows
  `#32770` dialog in rustypad; (7) `RUSTYFILES_DIALOG_OFF=1` Open — standard
  Windows dialog; (8) with `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE` and
  `RUSTYFILES_MULTI_INSTANCE` set, the picker still reached the normal
  RustyFiles session. In every scenario the rustypad owner window was disabled
  while modal, Escape closed the dialog, the owner was re-enabled and the app
  stayed alive. Functional check through the RustyFiles picker: Save As to a
  new name `copy.txt` wrote `xhello` and retitled the window to `copy.txt -
  rustypad`; overwriting an existing `note.txt` required the overwrite prompt
  and a second Enter, then saved. Screenshots confirm the picker File name box
  with `Untitled.txt` / All files and the localized Russian filter `Текстовые
  файлы (...)` and Russian dialog title `Открыть`. **Not yet tested live:**
  RustyFiles not running (picker-only `--pick` process), selecting an existing
  file through the picker (an automated click attempt did not select; remains
  manual), the real isolated `test-addon.bat` stand, and the full lifecycle
  flow. The earlier note claiming `IFileDialog` was blocked was a test-harness
  artifact; the dialogs open and work.
- **Block B — save through links and `ReplaceFileW` (implemented).**
  `src/file_io.rs` now resolves symbolic links and directory junctions
  (`resolve_target`: canonicalizes the parent folder so intermediate
  links/junctions are followed, then follows the leaf symlink chain via
  `read_link`/`symlink_metadata` up to 64 hops; absolute and relative targets;
  root-relative targets are joined like Windows). The existing target is updated
  in place; the link itself is never replaced or deleted. Existing Windows
  targets are replaced with `ReplaceFileW(resolved_target, temp, null, 0, null,
  null)` (flags 0: no `REPLACEFILE_WRITE_THROUGH`, no `IGNORE_*` flags; temp
  handle closed first; temp created in the target folder, meeting the
  same-volume requirement). The sibling temp + rename path remains for
  new/absent targets and non-Windows. Creation time, DACL, alternate data
  streams and hidden attributes are preserved (verified locally by the
  integration test); hard links are broken by `ReplaceFileW`, so other
  hard-link aliases keep the old content (documented and tested).
  EFS/encryption/compression/owner/SACL preservation is **not** claimed or
  verified; EFS detection is still not implemented.
- **Block B retargeting, policy and errors.** `DiskFingerprint` gained
  `resolved_target: Option<PathBuf>`; `SaveExpectation::Match` compares the
  saved resolved target with the current one: a retargeted link (even when
  content/length/mtime are identical) returns the new
  `ConflictKind::Retargeted`. The retarget conflict has its own title/message
  in English and Russian and only `Cancel` + `Reload from Disk` buttons (no
  overwrite; the message states rustypad did not write to the new target).
  `app::same_as_current_path` uses the new public `file_io::same_file_path`:
  links are resolved first; existing paths are compared by exact
  `fs::canonicalize` result (on-disk case and long name instead of an 8.3
  alias; distinct files in case-sensitive Windows folders stay distinct); if
  exactly one path exists they are different; ASCII-case-insensitive comparison
  is only a fallback when both paths are missing or cannot be canonicalized.
  External-change, read-only and directory checks run against the
  resolved target while the logical path stays in `document.path`, the window
  title, dialogs and error messages. Missing parent → `ParentMissing`; dangling
  leaf links are kept, and saving through one (`Absent`/`ConfirmedOverwrite`)
  creates the target when its parent exists; `Match` with a missing target →
  `Conflict(DeletedExternally)`; missing target folder → `ParentMissing`; link
  cycles → new `SaveError::SymlinkLoop`; read-only target through a link →
  `SaveError::ReadOnly` with the logical link path. Resolution is repeated just
  before the replace; if the resolved path changed in between →
  `Retargeted`. A resolution race between the final re-check and
  `ReplaceFileW` remains best-effort (no handle-relative NT API). `ReplaceFileW`
  errors: Win32 2 → `Conflict(DeletedExternally)` (not `ParentMissing`),
  5/32/33 → `PermissionDenied`, 1175 → `ReplaceRemoveFailed`, 1176 →
  `ReplaceMoveFailed`, 1177 → `ReplaceIncomplete`, other → `Io`. Errors
  1175/1176/1177 keep the temp file (`keeps_temporary_file`) and have explicit
  English/Russian messages stating the possible states honestly (1175 both
  names kept; 1176 temp has the new text and the original may be missing or old
  because no backup name was requested; 1177 the old file was renamed to an
  unknown name in the same folder and the temp has the new text). The
  `Replace*` errors store and display the temp path without the Windows
  `\\?\`/`\\?\UNC\` verbatim prefix (`display_path`), and the wording says
  "temporary file"/"во временном файле" (no "next to it"/"рядом"). Other
  failures still remove the temp.
- **Tests and checks (2026-12-28).** Full `check.bat`
  (`RUSTYPAD_NO_PAUSE=1`) passed on 2026-12-28: fmt `--check`, `cargo check`,
  `clippy -D warnings`, tests, debug build, release build and `cargo audit`
  0.23.0 exit 0 (two allowed unmaintained transitive-crate warnings). Tests:
  **128 passed** (77 unit + 29 `file_io` + 16 `recovery` + 6 `startup`). New
  `tests/file_io.rs` tests: junction folder following, hard-link alias old
  content, Windows `ReplaceFileW` hidden/ADS/DACL/creation time preservation
  (uses `icacls` + `GetNamedSecurityInfoW`/
  `ConvertSecurityDescriptorToStringSecurityDescriptorW`), symlink
  absolute/relative/chain save, cross-folder symlink save (link in a different
  folder from its target: target updated, no temp debris left in the link
  folder, plus Save As over it), Save As over a symlink, retarget conflict
  with identical metadata, read-only target via symlink, dangling link policy
  and symlink loop. Unit tests cover the `ReplaceFileW` error-code mapping
  (2/5/32/33/1175/1176/1177), `keeps_temporary_file` and `display_path`
  verbatim-prefix stripping; i18n tests cover the new EN/RU strings.
  Independent reviewer verdict: **APPROVE** (no BLOCKER/HIGH/MEDIUM); LOW
  fixes applied (SAFETY comments on all new COM unsafe call sites, corrected
  `SaveError` enum doc, normalized verbatim temp path + wording, canonical
  existing-path comparison, cross-folder symlink test). **Honesty caveat:** 8
  file-symlink tests **skipped their bodies locally** because this non-admin
  machine has Developer Mode off (`symlink_file` fails with Windows error
  1314; the helper prints an explicit `SKIP`, and asserts/panics if `CI` or
  `GITHUB_ACTIONS` is set so CI cannot silently skip). Junction, hard-link and
  `ReplaceFileW` metadata tests ran and passed locally. The symbolic-link
  regression tests still need a symlink-capable machine/CI (GitHub
  `windows-latest` is expected to allow symlink creation but has not actually
  run them yet; the owner can enable Developer Mode or run elevated). A
  docs-sync re-run of `cargo test --locked` on 2026-12-28 observed 77/29/16/6
  counts and the 8 `SKIP` lines (including `cross-folder symlink`).
  `Cargo.lock` unchanged; no new crates.
- **Still pending for 0.2.0:** version bump (still `0.1.0`), commits/push, local
  fresh release/tag and GitHub Actions run, `scripts/prepare-addon-entry.ps1`
  replace-existing-entry mode and catalog update (new VirusTotal link, PR title
  style), the "Everyday comfort" features (tabs, find/replace, line numbers,
  recent files, font selection, drag and drop, larger files), optional
  `locales`, the owner manual checklist items in the local
  `docs/MANUAL_TESTING.md`, and a real version-to-version update from 0.1.0.
  The working tree is uncommitted on base HEAD `d674dd6`; local `main` is 4
  commits ahead of `origin` (`31ceda6`) and not pushed.

## Post-acceptance status and 0.2.0 plan (2026-12-27/28)

- **Catalog listing accepted.** PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) ("Add rustypad to
  the add-on catalog", author `thebefast6239`, head
  `f7e915ac076660c0ea38ae698cee5f5c40cafa46`; only `addons.json`, +27/-0) was
  merged by maintainer `gelenmedya` on 2026-12-27T21:05:44Z; merge commit
  `c4f5c9542496a844658bcefc757f35142ab2d3de`. Maintainer commit `471d0a4c`
  ("rustypad's list entry is written like the others", 2026-12-27T21:03:35Z)
  changed only whitespace (6→2 spaces) and wrote `'` instead of `\u0027`;
  parsed JSON of the entry equals the generated entry (key order identical). No
  semantic changes were made by the maintainer.
- **Verified upstream state.** `gelenmedya/rustyfiles` `main` =
  `b7be8850e69ed6e1def58d20178dfd16e7b3a38d` (2026-12-27T21:26:12Z; moved
  during the check from `471d0a4c`). Upstream `addons.json` at `b7be8850` has
  **25 entries**; `rustypad` is 24th (0-based index 23), the 25th/last is
  `dockplay` (added by PR #6876 after rustypad). rustypad entry: `version`
  0.1.0, `license` MIT, `by` community, `author` thebefast6239, `experimental:
  true`, source and release URLs, SHA-256 `d1d6b8dc…880bd`, size 6528740, icon
  + 4 screenshots, no `uninstall`, no `locales`. It is marked **experimental**
  like every new community add-on.
- **Maintainer review (PR #7018 comments, all verified).** Maintainer read the
  source at `v0.1.0` (disk, registry, network, CLI, release workflow):
  confirmed it does what the description says, no network connection, registry
  read-only, vendored renderer differs in only the single line, ZIP hash
  matches GitHub's. Requested the VirusTotal scan link required by
  `docs/addons.md`; the owner supplied
  <https://www.virustotal.com/gui/file/d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd>
  and committed to address symbolic links and permissions in the next release
  with regression tests. Merge comment confirmed the scan showed no detections,
  source clean, entry SHA-256 matches the release, and that the maintainer only
  tidied the spacing. For the **next version**: change version, release link,
  SHA-256 and size in the entry and put the new VirusTotal link in the pull
  request; PR title style follows `docs/addons.md` (e.g. "rustypad in the add-on
  list is 0.2.0"); suggested `ReplaceFileW` for existing files. Also invited
  contributors to <https://discord.gg/rustyfiles> (owner-only optional action;
  agents do not contact).
- **Dialog research finding (owner-reported gap; historical for 0.1.0).**
  RustyFiles' own Open/Save picker is delivered through a per-user COM hook
  for `IFileOpenDialog`/`IFileSaveDialog` (not a documented add-on API).
  rustypad 0.1.0 used legacy `comdlg32` dialogs
  (`GetOpenFileNameW`/`GetSaveFileNameW`), which the hook did not intercept,
  so the standard Windows dialog appeared. **Status 2026-12-28:** the COM
  `IFileOpenDialog`/`IFileSaveDialog` switch is implemented in the uncommitted
  0.2.0 working tree (block A above); the picker appears when the user's
  integration hook is enabled. Still not a documented add-on API; live checks
  and remaining manual items are recorded in "0.2.0 work in progress" above.
  Details in `docs/INTEGRATION.md` §3.1.
- **Save safety follow-up (maintainer request; historical for 0.1.0).**
  0.1.0's `write_text_file` wrote a sibling temp file and renamed it over the
  target; on Windows that replaced a symbolic link itself and lost hand-set
  permissions/ACLs/hidden attributes/ADS/creation time. **Status 2026-12-28:**
  implemented in the uncommitted 0.2.0 working tree (block B above): symbolic
  links/junctions are resolved and the link target is updated, existing files
  use `ReplaceFileW` (creation time/DACL/ADS/hidden verified locally), with
  retarget detection, dangling-link policy, error mapping and regression tests.
  8 file-symlink tests skipped locally (non-admin, error 1314); test details
  and limits are in "0.2.0 work in progress" above.
- **Fresh upstream check (2026-12-27 21:25–21:33 UTC).** `docs/addons.md`
  unchanged since `52ab3c6c` (confirms VirusTotal requirement lines 36–38 and
  update = newer version + new files line ~155); releases unchanged (`v1.3.4`
  stable, `v1.3.5-beta.2` prerelease; workspace version `1.3.5-beta.2`);
  `rf-gpui` pin unchanged; add-on contract unchanged (launch `--theme <...>
  --lang <...>` + `RUSTYFILES_LOOK` only; no dialog env var/API);
  `addons_page.rs` has only a 3-line hypersnip settings-search fix. Installed
  main RustyFiles was observed as `1.3.5-nightly.20261227.ga6a400d` (earlier
  isolated test copy `…20261225.g71619f2`). Details in
  `docs/UPSTREAM_TRACKING.md`.
- **Local Git.** Local `main` = `d674dd6` is 4 commits ahead of `origin`
  (`31ceda6`), not pushed: post-tag `0635357`, `073a5c4`, `2f50c1d`, `d674dd6`
  (plus the uncommitted 0.2.0 working tree changes on top of `d674dd6`). Tag
  `v0.1.0` = `31ceda6`; none of the post-tag commits or 0.2.0 changes are in
  the published 0.1.0 archive.

## Implemented

### RustyFiles integration

- `look.json` v1 reader/watcher (`src/look.rs`): all fields (`version`, `theme`,
  `theme_setting`, `language`, `accent`, `font`, `text_percent`, `material`,
  `glass` five values, all 16 semantic `colors`), `#RRGGBB`/`#RRGGBBAA`,
  path via `RUSTYFILES_LOOK` or two folders above the exe, byte-comparing 500 ms
  watcher robust to atomic replacement, missing/empty/corrupt/future files,
  unknown fields/values.
- Appearance resolver (`src/theme.rs`): Follow RustyFiles default; explicit
  local theme override (System/Light/Dark/Black) reversible from Settings;
  priority local > look.json > CLI > system > defaults; old 0.1.0 settings never
  block following; real Light/Dark/Black/System palettes with alpha composition
  and RustyFiles `glass_washes` surface scaling.
- Window materials (`src/materials.rs`): Solid, Mica, Mica Alt, Acrylic (real
  DWM backdrops, dark-mode attribute synced with theme), HyperGlass via pinned
  `rf-glass` git rev `d8a815dac73a374ae00fd76a747cae0e1d870ca8`; starting state
  keeps Mica/Solid, Running makes GPUI transparent, failure falls back to
  Acrylic/Solid; detaches on material change/window close.
- Vendored `vendor/gpui_renderer_d3d11` (official 0.3.0, Apache-2.0) with the
  single-line topmost composition target fix (documented, matches rf-gpui) so
  HyperGlass runs on official GPUI 0.3.0 + gpui-component 1.1.0.
- Fonts/scaling: UI font from `look.json` with installed fallback, separate
  mono editor font, `text_percent` 87/93/100/112/125 scaling with measured
  localized menus and scaled dialogs/status/buttons.
- Localization (`src/i18n.rs`): all fixed UI strings in English and Russian,
  English fallback for other languages, localized file errors and native dialog
  labels, live switching without restart/document loss; recovery failure
  strings EN+RU (`RecoveryStatusFailed`, `RecoveryCleanupFailed`,
  `RecoveryRestoreFailed`, `RecoveryDiscardFailed`, `RecoveryCloseWarning`).
- CLI (`src/cli.rs`): `--theme system|light|dark|black`, `--lang <code|system>`,
  `--open <path>`, `--`, file path, spaces/Unicode/Cyrillic/relative paths,
  unknown flags ignored, safe ambiguous-value strategy.
- Settings (`src/settings.rs`): `%APPDATA%\rustypad\settings.json`, legacy
  `%APPDATA%\RustyPad\settings.json` fallback, `RUSTYPAD_CONFIG_DIR` override;
  no document text stored.
- Local recovery (`src/recovery.rs`, `src/app.rs`) — pre-release hardening:
  - `recovery::remove_all` removed; no folder-wide deletion anywhere. Restore
    and Discard touch only the offered snapshot via `remove_record_checked`
    (canonical `recovery-<pid>-<stamp>.json`, filename pid/stamp must match the
    JSON, version 1, exact record equality; missing/mismatch/corrupt/future
    files preserved). Other live/dead instances, corrupt/future/mismatched/
    non-canonical files and unrelated files are untouched.
  - `read_record` validates the canonical filename (digits only, no leading
    zeros) + pid/stamp match + version 1. Snapshot v1 schema unchanged
    (`version`, `pid`, `stamp`, `saved_at_ms`, `original_path`, `encoding`,
    `line_ending`, `text`). Empty text is readable but never offered.
  - `write_record` (atomic temp+rename; timer snapshots) and
    `write_record_synced` (+ `sync_all`; restore handoff and pre-prompt flush).
  - Safe restore handoff (`handoff_restore`): writes and `sync_all`-flushes the
    restored document's new snapshot (current pid/stamp; text/encoding/line
    ending copied; `original_path: None`) **before** checked-removing the
    offered source. Returns `RestoreHandoff { new_path, source_removed,
    source_cleanup_error }`; missing/changed source is benign; removal I/O
    error is surfaced and retried while the restore still succeeds. Rejects
    empty text or colliding path before disk. Handoff write failure keeps the
    dialog open with an inline localized danger error; source/document/editor/
    session untouched.
  - Timing: 900 ms trailing debounce after typing stops + a single 2 s
    max-interval watchdog during continuous typing (no leading write on the
    first keystroke). Writes are synchronous on the UI thread in 0.1.0.
  - `flush_recovery_sync` before every unsaved prompt (window close and menu
    New/Open/Exit): rewrites synced when dirty/failed or the recorded snapshot
    file is missing; `session_path` updated only after a successful write;
    failures keep the previous snapshot, `dirty` and `write_failed`.
  - Surfaced failures: status bar danger label `Recovery copy not saved` /
    `Копия не сохранена` when modified and a write failed; `Old recovery copy
    not removed` / `Старая копия не удалена` for cleanup failures (own/pending
    source or startup stale-temp cleanup); unsaved prompt appends
    `RecoveryCloseWarning`; recovery dialog shows inline danger errors for
    Restore/Discard I/O failures. No document text/paths in any message.
  - Discard removes only the offered record (I/O error keeps the dialog open);
    Not Now/Escape keeps it. One dead snapshot is offered per start; siblings
    are preserved for later starts; multiple processes are allowed.
  - `pending_source` retries checked removal of a source not removed during
    handoff on the next successful snapshot write/clear.
  - Startup `cleanup_stale_temps` / `cleanup_stale_temps_in`: only canonical
    `recovery-<pid>-<stamp>.json.tmp` of dead PIDs; complete valid non-empty
    dead-owner temp promoted when no final or final is older; redundant older
    temp removed when final valid and `saved_at_ms >=`; partial/corrupt/empty/
    future/mismatch temp and corrupt/future/mismatched final preserved;
    failures counted (`TempCleanupReport { promoted, removed, failed }`) and
    shown as a status warning until the next start.
  - Lifecycle: save success/load/New/discard/clean close clear only own session
    snapshot + pending source, never offered/sibling snapshots.
- Base editor (MVP preserved): New/Open/Save/Save As/Exit, editing, clipboard,
  Undo/Redo, Unicode/Cyrillic/emoji, UTF-8/BOM, CRLF/LF preservation, atomic
  saves, external-change conflict dialog, read-only/binary/encoding errors,
  16 MB read limit, Word Wrap, status bar, native dialogs (0.1.0 used legacy
  `comdlg32`; the uncommitted 0.2.0 working tree uses COM
  `IFileOpenDialog`/`IFileSaveDialog`, resolves symbolic links/junctions and
  uses `ReplaceFileW` for existing files — see "0.2.0 work in progress").

### 0.2.0 working-tree changes (uncommitted, 2026-12-28)

- `src/file_dialog.rs`: COM `IFileOpenDialog`/`IFileSaveDialog` dialogs and
  `use_default_picker_session` (clears inherited RustyFiles instance env vars
  once at startup).
- `src/file_io.rs`: `resolve_target`, symlink/junction-aware saving,
  `ReplaceFileW` for existing Windows targets, `DiskFingerprint.resolved_target`
  + `ConflictKind::Retargeted`, `same_file_path`, `SaveError::SymlinkLoop` and
  `ReplaceRemoveFailed`/`ReplaceMoveFailed`/`ReplaceIncomplete`.
- `src/app.rs`: retargeted-link conflict dialog (Cancel + Reload from Disk
  only), `same_file_path` for the same-document check, startup env cleanup.
- `src/i18n.rs`: EN/RU retargeted title/message and messages for the new save
  errors.
- `Cargo.toml`: explicit `Win32_UI_Shell_Common`, `Win32_Storage_FileSystem`,
  `Win32_Security`, `Win32_Security_Authorization`; removed
  `Win32_UI_Controls_Dialogs`.
- `tests/file_io.rs`: 11 new integration tests (8 file-symlink tests skipped on
  this non-admin machine); `tests/startup.rs` fixture updated for
  `resolved_target`.
- Verification and remaining work: "0.2.0 work in progress" above.

### Packaging, CI, scripts, docs

- `package.bat` builds catalog-shaped `dist\rustypad-0.1.0-x64.zip` (root
  `rustypad.exe`, README, LICENSE, THIRD_PARTY_NOTICES), `.sha256`,
  `rustypad-256.png`, local `package-manifest.json`; verifies ZIP entries, MZ
  header, icon 256×256, hash/size. Latest local build (rebuilt after the final
  code and shipped-documentation edits on 2026-12-27): **6,528,611 bytes**, SHA-256
  `f325a8b788013e50d5638515f44e7751c063f41558542307d480cb312b32e22e`
  (local only — **never** for catalog).
- `.github/workflows/release.yml` (rewritten; the previous file was invalid
  YAML — a here-string terminator at column 0 inside a `run: |` block, PyYAML
  failed at line 161):
  - Trigger `push` tags `v*.*.*` only; top-level `contents: read`; concurrency
    `release-<tag>` with `cancel-in-progress: false`; main pushes never
    publish.
  - Job `build` (`contents: read`, `windows-latest`): checkout v4.2.2 with
    `persist-credentials: false`; Rust 1.100.0; cache v4.2.3 key suffix
    `audit-0.23.0`; install/verify pinned `cargo-audit` 0.23.0 into
    `~/.cargo-audit` (direct binary must print exactly `cargo-audit 0.23.0`;
    stale copy removed/reinstalled); Validate step (only step with `GH_TOKEN`
    env) checks tag regex, `GITHUB_REF_TYPE`/`GITHUB_REF`, `Cargo.toml`
    name/version, tag == `v<version>`, `HEAD == GITHUB_SHA`, `Cargo.lock`
    tracked + SHA-256 recorded, remote tag resolves to `GITHUB_SHA`, compare API
    `GITHUB_SHA...main` status `ahead`/`identical` (fail on behind/diverged/
    error); fmt/check/clippy/test/audit; `scripts\package.ps1` with
    `RUSTYPAD_NO_PAUSE=1`; robust `Cargo.lock` check (tracked, diff against
    HEAD empty, untracked status empty, SHA-256 unchanged); create
    `dist/release-bundle` with exactly 5 files (`zip`, `.sha256`,
    `rustypad-256.png`, `release-metadata.json` with `origin: github-actions`
    + run_url/commit/tag/version/size/sha256, `release-notes.md`) after
    hash/size/icon/ZIP checks; upload-artifact v7.0.2 as
    `rustypad-release-bundle` (`if-no-files-found: error`).
  - Job `publish` (`needs: build`, permissions `contents: write` only,
    `windows-latest`, no checkout, 3 steps): download-artifact v8.0.2;
    local bundle verification with no token (tag/version, exact 5 files,
    metadata fields incl. exact run URL, ZIP size/SHA-256/`.sha256` line, ZIP
    root entries exactly LICENSE/README.md/THIRD_PARTY_NOTICES.md/rustypad.exe,
    no nested paths, MZ header, icon 256×256, non-empty notes; never executes
    downloaded files); final step (`GH_TOKEN` only here): recompute 4 asset
    hashes/sizes, verify remote tag == `GITHUB_SHA`, discover existing release
    via GraphQL `release(tagName)` + REST by id, verify published matching
    release (bot author/uploader, tag, not prerelease, uploaded state, sizes,
    digest `sha256:` or authenticated download+hash fallback, browser URLs) and
    exit 0 without mutation; mismatch/foreign author/prerelease fails closed;
    existing bot draft deleted by release id only (never tag/`--cleanup-tag`),
    foreign draft refused; `gh release create <tag> --repo <repo>
    --verify-tag --draft` with 4 assets, re-verify draft, `gh release edit
    --draft=false`, re-verify published and print `html_url`. `--repo` on
    every `gh release` command; no `${{ github.ref_name }}` interpolation into
    run scripts.
  - Four vetted official actions (all `actions/*`, SHA-pinned, verified
    2026-12-27 against the GitHub API and `action.yml`): checkout v4.2.2
    `11bd71901bbe5b1630ceea73d27597364c9af683`; cache v4.2.3
    `5a3ec84eff668545956fd18022155c47e93e2684`; upload-artifact v7.0.2
    `cf430e030ddbb5b0abf93d22962f4752f3646cd9`; download-artifact v8.0.2
    `9000827ccba6bdab643e8b6fd33ac0654aef8333` (node24 lines for
    upload/download). No third-party actions/secrets; only scoped ephemeral
    `github.token`.
  - Reruns: full "Re-run all jobs" after a release is published rebuilds the
    ZIP with new timestamps/hash and fails closed without mutating; a
    publish-only rerun with the original artifact is a no-op; tags and
    published releases are never deleted. Real clean-history GitHub Actions
    runs on 2026-12-27: CI run `52125419364` success; Release run `52125424062`
    on tag `v0.1.0` (`31ceda6`) — `build` job success and `publish` job
    success (post-publish asset/URL verification passed live); release
    `v0.1.0` published with 4 assets by `github-actions[bot]`. The earlier
    pre-clean run (CI `52118822362`, Release `52118855807`) is historical only,
    not provenance; see "Public release, catalog and upstream verification"
    below.
- `.github/workflows/ci.yml`: checkout with `persist-credentials: false`;
  pinned `cargo-audit` 0.23.0 install/verify + cache suffix `audit-0.23.0`;
  still `contents: read`, main/PR only, never publishes.
- Local scripts: `scripts/common.ps1` `$RequiredCargoAuditVersion = '0.23.0'`,
  `Find-CargoAudit` + `Get-CargoAuditVersion` (direct binary);
  `scripts/setup.ps1` installs/verifies `cargo-audit --locked --version 0.23.0`
  (`--force` if wrong); `scripts/check.ps1` requires 0.23.0, otherwise marks the
  check failed and tells the owner to run `setup.bat`.
- `scripts/test-recovery-e2e.ps1` / `test-recovery-e2e.bat`: automated
  real-process recovery check (Win32 `PostMessageW` `WM_CHAR`/Enter against
  `target\release\rustypad.exe`; builds release if the default exe is missing;
  `-Exe`, `-TypingMilliseconds`; isolated `%TEMP%\rustypad-recovery-e2e-<guid>`
  as `RUSTYPAD_CONFIG_DIR`, removes `RUSTYFILES_LOOK`, restores env, removes
  temp, stops only own PIDs, synthetic marker only, never prints document
  text). Checks continuous typing ~3.2 s without pause creates a snapshot for
  the running pid; forced termination keeps it; relaunch + Enter Restore writes
  a new-pid snapshot with identical text and removes the source before typing
  with no `.json.tmp`; kill immediately after Restore keeps the snapshot;
  second restore works; started processes stopped; temp dir removed. Requires
  an interactive Windows desktop; not part of `check.bat`/CI; not a substitute
  for manual GUI review.
- `scripts/test-addon-lifecycle.ps1` / `test-addon-lifecycle.bat`:
  owner-guided semi-automated isolated RustyFiles Remove/Update verifier
  strictly under `dist\test-addon` (never main RustyFiles/rustypad config).
  Options `-SkipPackage`, `-SkipRecoveryCheck`, `-TimeoutSeconds`,
  `-PollMilliseconds`, `-RustyFilesExe`; `RUSTYPAD_NO_PAUSE` skips only the
  final pause. Phases: Install 0.1.0 from local manifest → Open → type unsaved
  text & wait → verify snapshot in isolated `rustypad-config\recovery` →
  Remove while running with unsaved text (process ends, `addons\rustypad`
  removed, `look.json` remains, settings/recovery snapshot survive) → optional
  standalone recovery check → local Update simulation (copy local zip as
  `rustypad-0.1.1-x64.zip`, rewrite the single isolated manifest
  `dist\test-addon\addons.json` to 0.1.1; owner Refresh/Update → `installed.json`
  0.1.1, 0.1.1 exe hash identical, old 0.1.0 folder removed unless an old
  process still runs, look/config/recovery preserved) → optional Open →
  cleanup stops only processes under `dist\test-addon`; prints PASS/FAIL/NOTE
  and writes `dist\test-addon\lifecycle-report.json` (`origin:
  local-simulation`). Caveat: after the standalone check its snapshot is kept
  on purpose; in the update phase, if the recovery dialog appears for that
  kept snapshot, press **Not Now / Escape** (Restore/Discard consume it and
  the preservation check fails with an explanatory message; rerun). Local
  simulation only, not public HTTPS.
- `scripts/prepare-addon-entry.ps1` (fixed in post-tag commits `0635357` and
  `073a5c4`, not in the published 0.1.0 ZIP): verifies public CI release
  provenance and assets, downloads/checks ZIP size/SHA-256/structure/icon (now
  exactly the four expected root names `LICENSE`, `README.md`,
  `THIRD_PARTY_NOTICES.md`, `rustypad.exe` and `rustypad.exe` MZ signature),
  generates final `dist\addons-entry.json`, minimal `dist\addons.patch`,
  `dist\addons.json.new`. `0635357`: Windows PowerShell 5.1 with Git
  `core.autocrlf=true` safety (passes `git -c core.autocrlf=false`, temporarily
  relaxes EAP around native git calls and checks `$LASTEXITCODE` explicitly;
  remote `git remote get-url` hardened too). `073a5c4`: single backslashes in
  generated `description`/`usage` paths (`%APPDATA%\rustypad`,
  `%LOCALAPPDATA%\rustypad`, `%APPDATA%\rustypad\settings.json`; raw JSON
  normal `\\` escapes). Plain invocation verified against the public release
  (artifacts are gitignored local files, not committed).
- Templates: `docs/addons-entry.template.json`,
  `docs/upstream-addons.patch.template` — historical/illustrative placeholders
  only, kept because `addon-check.ps1` requires the files; **not submittable**
  (the patch template no longer applies to current upstream `main`). Real
  deliverables are `dist\addons-entry.json`, `dist\addons.patch`,
  `dist\addons.json.new` generated by the script into gitignored `dist\`.
- Owner scripts: `setup.bat`, `run.bat`, `check.bat` (adds release build),
  `build.bat`, `package.bat`, `test-addon.bat` (isolated copied RustyFiles,
  local or `-PublicEntry` manifest), `test-addon-lifecycle.bat`,
  `test-recovery-e2e.bat`, `addon-check.bat`.
- Docs: public README, AGENTS, CHANGELOG, ROADMAP, ARCHITECTURE, INTEGRATION,
  ADDON_COMPLIANCE, ADDON_SUBMISSION, RELEASE, THIRD_PARTY_NOTICES updated.
  Owner-only Russian guides (`OWNER_GUIDE.md`, `docs/FIRST_RELEASE.md`,
  `docs/MANUAL_TESTING.md`) are local-only: listed in `.gitignore` and never
  committed or published in the public repository.
- Real screenshots in `docs/screenshots/`: light, dark, black, HyperGlass over
  colorful window, HyperGlass over real RustyFiles, side-by-side RustyFiles +
  rustypad with the same look, Russian Settings/About, English unsaved dialog.

### Autonomous engineering system (OpenCode Desktop)

- Project OpenCode V2 config (`opencode.jsonc`): default primary agent
  `orchestrator`, `experimental.subagent_depth: 1`, maximum-autonomy shared
  permissions (read/shell/external-directory/webfetch/websearch allowed without
  `ask` prompts) and **35 hard-deny `policies`** for direct `git push`/`gh`/
  `cargo publish`, remote mutations, destructive history/filesystem/system
  commands, and shell HTTP commands. (The initial baseline configuration used
  24 policies and a conservative shell allowlist; it was changed on 2026-12-27
  to maximum autonomy with 35 hard denies.)
- Ten roles in `.opencode/agents/`: orchestrator (primary, Engineering Lead)
  plus nine subagents (`upstream-guardian`, `researcher`, `architect`,
  `designer`, `engineer`, `qa`, `reviewer`, `release`, `docs`). One-level
  delegation: every subagent denies `subagent`; orchestrator allows only the
  nine specialist IDs. Read-only roles deny `edit`; write roles have bounded
  path scopes; all custom agents deny `execute` (Code Mode) and `question`.
  Role restrictions and write scopes are unchanged by the permission update.
- Eight on-demand skills in `.opencode/skills/`: `rustyfiles-upstream`, `gpui`,
  `hyperglass`, `windows`, `data-safety`, `testing`, `release`, `ui-design`.
- Eleven orchestrator commands in `.opencode/commands/`: `/develop`, `/fix`,
  `/polish`, `/sync-upstream`, `/addon`, `/audit`, `/verify`, `/release`,
  `/status`, `/resume`, `/team-check`.
- Local ignored state in `.agent/` (`state.json`, `current-task.md`,
  `reports/`) and documented session recovery/Upstream-First/API
  verification/Quality Gates/repair loop in `AGENTS.md`,
  `docs/AGENT_SYSTEM.md`, `docs/UPSTREAM_TRACKING.md` and the Russian section
  "Работа с rustypad через OpenCode Desktop" in the local, Git-ignored
  `OWNER_GUIDE.md`.
- Runtime autonomy check (2026-12-27, same day after the change): effective
  last-match resolution for all 10 agents is `allow` for ordinary reads
  (including a `.env` probe file, overriding OpenCode's base ask rules),
  shell/PowerShell, Cargo/tests, local Git (`git add`/`commit`), external
  directories, `webfetch`/`websearch`, while edit boundaries, read-only roles,
  one-level delegation and the 35 hard-deny policies remain in force. A real
  `researcher` child (`opencode` runtime) read `.agent/reports/autonomy-probe.md`
  (`AUTONOMY_EDIT_OK`) and `.agent/reports/.env.probe` (`BASE_ENV_READ_OK`)
  with no permission prompt or rejection. Evidence: ignored
  `.agent/reports/autonomy-config-check.md` and probe logs. Not a complete
  sandbox (see `docs/AGENT_SYSTEM.md` §5 and Known limitations).
- Models: no agent pins a model; subagents inherit the orchestrator/session
  model (works with one provider/model, no model IDs invented). No hard
  concurrency/token/expense limit is claimed (soft cap: three active children).

## Verification performed (2026-12-27)

This section is the 0.1.0 verification record (2026-12-27). The uncommitted
0.2.0 working-tree checks (2026-12-28: full `check.bat`, 128 tests with 8
file-symlink skips, 8 live dialog scenarios, reviewer APPROVE) are in
"0.2.0 work in progress" above.

### Public release, catalog and upstream verification (final, after public release)

All facts below were verified from the public GitHub API/HTML, fresh clones,
real GUI checks in an isolated RustyFiles copy, automated tests, the
independent reviewer and upstream-guardian. Ignored evidence:
`.agent/reports/addon-public-https-verification.md` (GUI run).

**Public repository, clean history, CI and release (Stage B done)**
- Public repo <https://github.com/thebefast6239/rustypad> recreated clean (id
  1513876191, public, created 2026-12-27T14:47:57Z). Clean `main` history = 3
  commits: `7b4bd9b` initial snapshot → `3d5cb91` fix publish draft-URL check →
  `31ceda6` docs/actions record. `main` = `origin/main` = tag `v0.1.0` =
  `31ceda69c7421c6b0afc4ea72879722973427ca8` at release time. Later commits on
  `main` (`0635357`, `073a5c4`, `2f50c1d` and later docs) are post-release and
  **not** in the published 0.1.0 archive; at the 0.1.0 release check local
  `main` (`2f50c1d`) was 3 commits ahead of `origin`, not pushed (now
  `d674dd6`, 4 ahead, plus the uncommitted 0.2.0 working tree — see above).
- Fresh temp clone + API audit: only refs `main` + `v0.1.0`; 132 paths; no
  `OWNER_GUIDE.md`/`docs/FIRST_RELEASE.md`/`docs/MANUAL_TESTING.md` anywhere in
  history; no `.agent/`, `dist/`, `target/`, env/keys/secrets.
- GitHub Actions (only 2 runs on the clean repo, both success):
  - CI run `52125419364` (push `main`, `31ceda6`): success 14:49:36–15:15:27Z,
    job `161179734071` "Format, lint, test, build, audit (Windows x64)":
    <https://github.com/thebefast6239/rustypad/actions/runs/52125419364>
  - Release run `52125424062` (tag `v0.1.0`, `31ceda6`): success. Job
    `161179747478` "Test, package and create release bundle (read-only)"
    14:49:40–15:06:09Z success; job `161186198280` "Publish verified release
    bundle (contents: write only)" 15:06:11–15:06:23Z success:
    <https://github.com/thebefast6239/rustypad/actions/runs/52125424062>
  - Old pre-clean runs (`52118822362`/`52118855807`) are historical only, not
    provenance.
- Public release `v0.1.0` (release id 499676540):
  <https://github.com/thebefast6239/rustypad/releases/tag/v0.1.0> — published
  2026-12-27T15:06:22Z, draft false, prerelease false, author
  `github-actions[bot]`, target `main`; exactly 4 assets, all uploaded by
  `github-actions[bot]`:
  - `rustypad-0.1.0-x64.zip` — **6,528,740 bytes**, SHA-256
    `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`;
    <https://github.com/thebefast6239/rustypad/releases/download/v0.1.0/rustypad-0.1.0-x64.zip>
  - `rustypad-0.1.0-x64.zip.sha256` — 89 bytes, asset digest
    `sha256:ea2c36442ff9f72de3b78fff52623143299021a3ac83ea0b35a8a71e15ed7dc5`
  - `rustypad-256.png` — 6,969 bytes, asset digest
    `sha256:592ba3a772047816f588a735c3393d3710d2aa083f33456eac89ea5693a0b7a2`
  - `release-metadata.json` — 626 bytes, asset digest
    `sha256:21c04b0ab8b97820a9a8575441b080d7d55ea464e1a73d2b3cbbb4e07d0340f5`
- Public ZIP contents verified: exactly 4 root files `LICENSE`, `README.md`,
  `THIRD_PARTY_NOTICES.md`, `rustypad.exe` (MZ header); no nested/extra/personal
  files. Real install from public HTTPS unpacked exactly those 4 files; installed
  exe SHA-256 `912e37ac682731dfb3fef9ee3885a2fb34a33a8789aef142c2a50821e70f6b59`.
- Local build (`dist\package-manifest.json`, `origin: local-build`, 6,528,611
  bytes, SHA-256
  `f325a8b788013e50d5638515f44e7751c063f41558542307d480cb312b32e22e`) remains
  local only and is **never** catalog provenance.

**Script fixes and final catalog artifacts (commits `0635357` + `073a5c4`, post-tag, local artifacts)**
- `0635357`: `scripts/prepare-addon-entry.ps1` fixed for Windows PowerShell 5.1
  with Git `core.autocrlf=true` (previously EAP=Stop turned Git's stderr CRLF
  warning into a terminating NativeCommandError): passes
  `-c core.autocrlf=false`, temporarily relaxes EAP around native git calls and
  checks `$LASTEXITCODE` explicitly (remote `git remote get-url` hardened too);
  ZIP check requires exactly the 4 expected root names and `rustypad.exe` MZ
  signature.
- `073a5c4`: fixed cosmetic escaping in generated `description`/`usage` paths
  (single backslashes instead of doubled ones).
- Final plain invocation `powershell -NoProfile -ExecutionPolicy Bypass -File
  scripts\prepare-addon-entry.ps1` exit 0 (no env overrides) verified against
  the public release; deterministic local/gitignored artifacts:
  - `dist\addons-entry.json` 2,699 B sha256
    `f13bddbcd1a7f473571539ddb33a8fff1da22211994b07f89765ae621a183e1f`
    (parsed `description`/`usage` use single backslashes: `%APPDATA%\rustypad`,
    `%LOCALAPPDATA%\rustypad`, `%APPDATA%\rustypad\settings.json`; raw JSON has
    normal `\\` escapes)
  - `dist\addons.patch` 3,165 B sha256
    `ac9c4f8ae346d64496a8d245d79a4e0f60683547397e89df5bee605d5c9ac235` —
    38 lines, hunk `@@ -789,6 +789,33 @@`, 27 added data lines, 0 removed
  - `dist\addons.json.new` 90,073 B sha256
    `b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06` —
    24 entries (23 upstream unchanged + `rustypad` appended last)
- Upstream `main` advance during catalog verification (same day): the fresh
  upstream audit was at `fc08c41` (`addons.json` 21 entries, last `obriva`);
  when the script re-ran, upstream `main` was
  `f93bce69c831abe3babf22aa9fc613f9701aeb69` and `addons.json` had 23 entries
  (87,291 B, sha256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`), new
  entries since `fc08c41` including `mrpicker` and `rusty-rdc` (last existing
  entry before `rustypad`). During QA, upstream advanced again to
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c` (10 changed non-catalog files:
  rf-app archive_view/folder_view/image_cache/preview, rf-linux devices/platform,
  rf-ui input/layout & size, rf-win winkey fakes/service); `addons.json` was
  unchanged between `f93bce69` and `c34d2e7c` (same 87,291 B/sha256/23
  entries/last `rusty-rdc`). The patch applied cleanly and matched
  `dist\addons.json.new` byte-identically at both commits; old 23 entries
  unchanged. No full upstream audit was repeated after `fc08c41` (only
  `addons.json` unchanged + patch/tests). PR #7018 was opened with this patch
  and merged 2026-12-27T21:05:44Z; upstream `main` was later verified at
  `b7be8850` (25 entries; rustypad 24th, last `dockplay`). (The prior wording
  revision passed 13/13 at `fc08c41` with 21 entries; historical.)
- Entry content: `id/name: rustypad`, `version: 0.1.0`, `license: MIT`,
  `by: community`, `author: thebefast6239`, `experimental: true`, `source:
  https://github.com/thebefast6239/rustypad`, `files.x64` with the release URL,
  SHA-256 `d1d6...0bd` and size `6528740`, icon release URL, English
  `summary`/`description`/`usage`, 4 `screenshots` =
  `https://raw.githubusercontent.com/thebefast6239/rustypad/v0.1.0/docs/screenshots/rustypad-{light,dark,black,glass}.png`;
  no `uninstall`; no `locales`.
- `docs/addons-entry.template.json` and
  `docs/upstream-addons.patch.template` are now historical/illustrative
  placeholders only (kept because `addon-check.ps1` requires the files; the
  patch template no longer applies to current `main`); real deliverables are
  the generated files in gitignored `dist\` (not committed).

**Real public HTTPS GUI verification (isolated RustyFiles copy; owner's main RustyFiles untouched)**
Performed by the orchestrator on 2026-12-27 with
`scripts\test-addon.ps1 -SkipPackage -PublicEntry dist\addons-entry.json`:
copied installed RustyFiles `1.3.5-nightly.20261225.g71619f2` under
`dist\test-addon`, isolated configs; evidence in ignored
`.agent/reports/addon-public-https-verification.md`.
- **Install** via real Settings → Add-ons card (Community · thebefast6239,
  Experimental, Windows): downloaded ZIP from the public HTTPS release,
  RustyFiles checked SHA-256 against the entry, logo fetched; installed exactly
  `rustypad.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`;
  `installed.json` `{"version":"0.1.0","exe":"rustypad.exe"}`; card showed
  "Installed 0.1.0", 4 screenshots loaded, "v0.1.0 MIT 6.5 MB".
- **Open:** launched installed exe with `--theme system --lang system` and
  `RUSTYFILES_LOOK`; dark look.json (theme dark, material mica, accent
  `#4CC2FF`), English UI; typed `Public HTTPS release check: unsaved text ✓`
  via WM_CHAR → title `*Untitled - rustypad`, status Modified, recovery
  snapshot written (UTF-8 ✓ preserved).
- **Live look:** modified isolated `addons\look.json` dark/mica → light/solid;
  running rustypad switched live within ~1 s preserving unsaved text; restoring
  original look.json switched back live.
- **Remove while rustypad had unsaved text:** RustyFiles waited/terminated
  rustypad (window gone ~5 s), UI returned to `Install`; recovery snapshot
  preserved outside the add-on folder. Upstream nuance observed: two
  runtime-locked files (`rustypad.exe`, `THIRD_PARTY_NOTICES.md`) remained in
  the add-on folder on disk after remove because the process was exiting; not a
  data-safety issue.
- **Standalone relaunch** with isolated `RUSTYPAD_CONFIG_DIR`: "Unsaved text
  recovered" dialog; Enter/Restore restored exact text as a new modified
  untitled document; handoff wrote new-PID snapshot then removed old source
  snapshot (single record).
- Real version-to-version update through a second public release was **not**
  tested (only the earlier local same-bytes 0.1.0→0.1.1 manifest simulation);
  the full interactive `test-addon-lifecycle.bat` is still owner-manual.

**Upstream catalog test with the final entry**
- QA verified with the FINAL regenerated artifacts (`dist\addons.patch`,
  `3,165 B`, byte-identical to `dist\addons.json.new`) in temp shallow clones:
  - at `f93bce69c831abe3babf22aa9fc613f9701aeb69`: `cargo test -p rf-app --lib
    addons_page --locked` exit 0 — **13 passed, 0 failed, 0 ignored** (2889
    filtered out; compile 10m45s); supplementary `cargo test -p rf-app --lib
    who_made_an_addon --locked` 1 passed;
  - at `c34d2e7cd7660bb8c5479c327942f16b53989e3c`: same command exit 0 — **13
    passed, 0 failed, 0 ignored** (2892 filtered out); `who_made_an_addon` 1
    passed.
  In both runs only `addons.json` changed (23 existing entries unchanged, 24
  total), warnings were pre-existing upstream only, temp clones were deleted and
  upstream was untouched. Earlier at `fc08c41` with the previous wording
  revision: 13/13 (historical). The tests are generic catalog/list/search/logo/
  locale checks; they do not assert rustypad-specific URL/SHA-256/size (those
  come from release verification and the prepare script).

**Fresh upstream check (upstream-guardian, 2026-12-27 ~15:40 UTC; later check
2026-12-27 21:25–21:33 UTC — see "Post-acceptance status" above)**
- `gelenmedya/rustyfiles` `main` = `fc08c41c8be38840b4b6d126bbd736be5b518769`
  (2026-12-27T15:08:20Z, "Merge pull request #6854 …"); 577 commits ahead of
  previously verified `11c2033` (compare payload capped at 250 commits / 240
  files), 627 ahead of pinned `d8a815d` (derived). Upstream advanced later the
  same day to `f93bce69` then `c34d2e7c`; `addons.json` was unchanged between
  them (see catalog verification above); no full audit of post-`fc08c41`
  upstream changes was repeated.
- Releases unchanged: latest stable `v1.3.4` (2026-12-24T18:21:28Z), latest
  prerelease `v1.3.5-beta.2` (2026-12-26T19:15:55Z); workspace version
  `1.3.5-beta.2`.
- `docs/addons.md` changed once since last audited `c870ec2b`: commit
  `52ab3c6cf3e7badd11a17d3c54483bbd83ff5f72` (2026-12-27T05:35:46Z) adds
  optional `locales` map (localized `summary`/`description`/`usage` keyed by
  language code, missing fields fall back to English). Rules 1–7 and entry
  requirements unchanged; rustypad entry needs no `locales` (optional later).
- `addons.json` at `fc08c41`: 21 entries, last `obriva`; new entries since
  `11c2033`: `rustysweep`, `rfglide`, `obriva`; several updates/translations.
  Later at `f93bce69`/`c34d2e7c`: 23 entries, last `rusty-rdc` (new since
  `fc08c41`: `mrpicker`, `rusty-rdc`); final patch appends `rustypad` after
  `rusty-rdc`.
- `addons.rs`/`addons_page.rs` changes since `11c2033`: optional `locales`,
  `remove_start_entries()` cleanup when RustyFiles itself is uninstalled,
  off-UI-thread install/extension/browser-check caching, card state, locale
  display. Contract unchanged: launch `<exe> --theme <...> --lang <...>` + env
  `RUSTYFILES_LOOK=<addons folder>\look.json`, Open passes no file path; Remove
  runs catalog `uninstall` only if it starts with `--`, polls `running_in`
  ~3 s then `end_in`→`TerminateProcess`; generic add-on Update still does
  **not** stop a running process (`install_blocking` only special-cases
  hyperdrive/hyperdownload/hypersnip); `look.json` v1 schema/behaviour
  unchanged.
- `rf-gpui` pin unchanged
  (`99997d0a547bdcf5295c26cd5b29f4f0e21166e0`); `crates/rf-glass/src/engine.rs`
  changed +63/-7 since `11c2033` (`b9a34a3d`, `4f77a19a`, `ff20b630`: Windows
  10/Dock glass internals, no public API change). Keep rustypad pinned
  `rf-glass` rev `d8a815d`; do not bump without a separate dependency task.
- Catalog test constraints confirmed at `fc08c41`:
  `every_listed_add_on_names_a_logo…` requires `https://` icon;
  `who_made_an_addon` requires `by` community + `author`; search test asserts
  "hyper" returns exactly hyperdownload/hyperdrive/hypertask/hypersnip
  (rustypad safe); `every_listed_add_on_locale…` applies only when `locales` is
  present (absent for rustypad). **No mandatory adaptation for rustypad 0.1.0**;
  no dependency update.

**QA control checks and independent reviewer (at `31ceda6` + fixed scripts)**
- At `31ceda6` + script fix `0635357`: `cargo fmt --all -- --check`, `cargo
  check --all-targets --locked`, `cargo clippy --all-targets --locked -- -D
  warnings`, `cargo test --locked` (75 unit + 18 file_io + 16 recovery + 6
  startup = **115 passed**) all exit 0; PS 5.1 and pwsh 7.7.1 AST parse OK;
  `git diff --check` OK.
- At `073a5c4`: `cargo fmt --all -- --check`, `cargo clippy --all-targets
  --locked -- -D warnings`, `cargo test --locked` (115 passed) exit 0; script
  PS 5.1 + pwsh 7.7.1 AST parse OK (18,472 B, UTF-8 BOM, 311 CRLF);
  `git diff --check` clean.
- Independent reviewer verdict for `0635357`: APPROVE (no BLOCKER/HIGH/MEDIUM);
  LOW was docs sync (ZIP check description in `docs/RELEASE.md`, CHANGELOG
  script-fix bullet) — fixed in this docs update; NIT optional
  (case-insensitive ZIP names consistent with `package.ps1`/`release.yml`;
  single Read loop) — no code change.
- Independent reviewer delta review for `073a5c4`: APPROVE; flagged only stale
  docs facts (artifact hashes/sizes/upstream SHA, post-tag commit lists,
  appendix backslashes) — fixed in this docs update.

### Automated checks — pre-release hardening gate (historical; all passed at that time)

Run by the orchestrator after all code, CI, script and documentation changes on
2026-12-27 through `check.bat` / the direct commands below (final gate):

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | pass |
| `cargo check --all-targets --locked` | pass |
| `cargo clippy --all-targets --locked -- -D warnings` | pass |
| `cargo test --locked` | pass — **115 tests**: 75 unit + 18 `file_io` + 16 `recovery` + 6 `startup` |
| `cargo build --locked` | pass |
| `cargo build --release --locked` | pass |
| `cargo audit` (cargo-audit 0.23.0) | exit 0 — 0 vulnerabilities; 2 allowed warnings for unmaintained transitive crates `paste 1.0.15` (RUSTSEC-2024-0436) and `ttf-parser 0.25.1` (RUSTSEC-2026-0192), no fixed versions |
| `check.bat` (`RUSTYPAD_NO_PAUSE=1`) | exit 0 — all seven checks above passed, including the pinned cargo-audit 0.23.0 version gate |
| `package.bat` (final rebuild after docs, `RUSTYPAD_NO_PAUSE=1`) | exit 0 — `dist\rustypad-0.1.0-x64.zip`, **6,528,611 bytes**, SHA-256 `f325a8b788013e50d5638515f44e7751c063f41558542307d480cb312b32e22e` (local only; never for catalog) |
| `addon-check.bat` | exit 0 — Stage A PASS (at that time Stages B/C were expected pending; the release checks now look for `dist\release-metadata.json` + generated entry/patch — see final verification above) |
| `test-addon.bat -SkipPackage` | exit 0 — isolated stand prepared from the final ZIP; copied RustyFiles launched under `dist\test-addon` and was stopped by the orchestrator (only that guarded process); real UI clicks remain owner-manual (public HTTPS run now recorded above) |
| `test-recovery-e2e.bat` (`cmd /c`, Windows PowerShell 5.1) | exit 0 — 8/8 checks, `E2E_RECOVERY_OK` (verified twice by release after the `Get-FileHash` → `Get-Sha256Hex` fix, and once by the orchestrator; also passes via direct `powershell.exe -File`) |
| `prepare-addon-entry.ps1` | not run against a real release at that time (none existed); script parsed by PowerShell AST. Real run against the public release is recorded above |

### Pre-release hardening verification (categories kept separate)

- **Real-process recovery E2E (automated window messages, 2026-12-27):**
  `scripts/test-recovery-e2e.ps1` / `test-recovery-e2e.bat` passed against
  `target\release\rustypad.exe` (8/8 checks, exit 0, final `E2E_RECOVERY_OK`;
  temp folder and started processes cleaned up). Continuous typing produced a
  snapshot; forced kill kept it; Enter/Restore wrote the new-pid snapshot with
  identical text and removed the source with no `.json.tmp`; forced kill
  immediately after Restore kept the new snapshot; a second restore worked.
  The negative path (`-Exe` pointing to a missing file) fails cleanly. A
  Windows PowerShell 5.1 module-autoload issue (`Get-FileHash` unavailable
  when launched via `cmd`/`.bat` from PowerShell 7 `PSModulePath`, previously
  swallowed into a false "snapshot=none" failure) was found by the orchestrator
  and fixed by using the .NET `Get-Sha256Hex` helper; hashing failures are now
  surfaced as `hashError=...`. Re-verified via `cmd /c test-recovery-e2e.bat`
  (twice) and direct invocation. This is a real-process Win32 window-message
  check on an interactive Windows desktop, not a manual GUI visual review and
  not part of `check.bat`/CI.
- **Lifecycle script validation (local; full interactive flow NOT executed by
  agents):** `scripts/test-addon-lifecycle.ps1` parses with Windows PowerShell
  5.1 and pwsh 7.7.1 AST; helper checks passed 27/27; timeout smoke path exited
  1 as expected with a report and guarded cleanup; instruction/warnings checks
  passed. The full interactive Remove/Update flow needs the owner's clicks in
  the isolated RustyFiles window and remains owner-manual.
- **Release workflow validation (local):**
  PyYAML: old `release.yml` failed at line 161; new `release.yml` and `ci.yml`
  parse cleanly. Structural script checks passed; all embedded PowerShell `run`
  blocks parse with PS 5.1 (`5.1.26100.10248`) and pwsh 7.7.1. A temp-dir run
  of the metadata/bundle step with the real local package passed, and negative
  cases were rejected (tampered run_url/origin/commit/sha, extra file, ZIP byte
  change). The local bundle-verification step passed. The publish decision
  logic was exercised with a mocked `gh` across 9 scenarios (fresh publish,
  idempotent no-op, digest mismatch fail, bot draft replaced by id, foreign
  author refused, prerelease refused, wrong uploader fails, tag SHA mismatch
  fails, wrong URL fails) — all as expected.
- **First public GitHub Actions run (2026-12-27, pre-clean history):** the
  public repository `thebefast6239/rustypad` was created and `main` at
  `c3fd16b` plus tag `v0.1.0` were pushed at 13:55 UTC.
  - `CI` run `52118822362`: **success** — checkout, Rust 1.100.0, pinned
    `cargo-audit` 0.23.0 install, fmt, check, clippy, tests, release build and
    audit all passed.
  - `Release from version tag` run `52118855807`: `build` job **success**
    (tag/version/commit/main-ancestry and Cargo.lock checks, fmt/check/clippy/
    tests/audit, `package.ps1`, Cargo.lock re-check, metadata + 5-file bundle,
    upload of artifact `rustypad-release-bundle`, digest
    `sha256:9ba172bed0e3a035caa87c1744a72afdfbe1edaf52d7a9bb181942a35c41052a`).
    `publish` job downloaded and locally verified the bundle, then failed in
    "Create, verify and publish release idempotently" (job failed, no published
    release; raw logs require GitHub sign-in).
  - Root cause identified and fixed locally: draft-asset verification required
    the final public tag download URLs (`/releases/download/v0.1.0/...`) on a
    draft release, but draft assets use draft/untagged URLs. The draft check now
    verifies names/uploader/size/digest (or download-and-hash) and public
    download URLs are checked only after publishing; the publish step also emits
    a visible `::error title=Release publish failed::...` annotation with the
    exact failure message. The fix was later confirmed live on the clean-history
    release run `52125424062` (see final verification above).
  - **Historical only:** this run used pre-clean history containing owner-only
    guides and is not provenance. The public repo was later recreated clean and
    both clean-history runs succeeded (see final verification above); the old
    run/release must not be used for the catalog.
- **Independent review:** no BLOCKER/HIGH findings. 1 MEDIUM fixed (lifecycle
  script false-FAIL caveat) and 4 LOW addressed (3 code/script/test fixes; the
  2 s UI-thread serialisation cost documented; app-level coverage improved via
  the real-process E2E script); 2 SUGGESTION residuals remain (rare PID-reuse
  test flake; real Actions live API unverified). Fixes completed and the final
  state was re-checked by the orchestrator.
- **Manual/visual items NOT verified for the new UI:** the new status-bar
  warning labels (`Recovery copy not saved` / `Old recovery copy not removed`)
  and inline recovery-dialog error visuals are covered by unit tests only (EN
  and RU strings) and are **not visually verified**; manual checklist items
  include EN/RU text, text scales 87–125%, Windows DPI 125%/150%, unwritable
  recovery folder warnings.

### Agent system configuration (2026-12-27; historical baseline check)

- Installed environment verified: OpenCode Desktop `1.1.1`, bundled runtime
  `opencode v2.6.7`; project uses the OpenCode V2 project config schema.
- `opencode debug config` in this repository resolved
  `default_agent = orchestrator`, `experimental.subagent_depth = 1`, and
  `policies = 24` at the time of the baseline check (later changed to 35; see
  the autonomous engineering section above).
- `opencode debug agents` discovered `orchestrator` (primary) plus all nine
  custom subagents (`upstream-guardian`, `researcher`, `architect`, `designer`,
  `engineer`, `qa`, `reviewer`, `release`, `docs`) with the expected `mode` and
  merged permissions (read-only roles deny `edit`, every custom subagent denies
  `subagent`/`execute`/`question`, orchestrator allows only the nine specialist
  IDs after denying `subagent=*`).
- Server log confirmed all 8 skills discovered/rescanned and command watcher
  updates received for `.opencode/commands`; repository check counts: 10 agent
  files, 11 command files, 8 skill directories; `.agent/` is ignored by Git.
- Automated baseline re-run on 2026-12-27 during that task:
  `cargo fmt --all -- --check` pass, `cargo check --all-targets --locked` pass,
  `cargo clippy --all-targets --locked -- -D warnings` pass,
  `cargo test --locked` pass — 87 tests at that time (63 unit + 18 `file_io` +
  6 `startup`), `cargo build --locked` pass, `cargo build --release --locked`
  pass, `cargo audit` exit 0 — 0 vulnerabilities, same two allowed unmaintained
  warnings.
- Upstream fresh check at that time (2026-12-27): RustyFiles `main` at
  `9a1166957b35c23dea776cad9b525fff773bba34`. A later fresh check the same day
  (see `docs/UPSTREAM_TRACKING.md`) verified `main` at
  `11c2033d1ac856f548b64429a601d7ed9e0a987b` (50 commits after the pinned
  baseline; no add-on contract changes).
- **Runtime delegation smoke test (real, 2026-12-27):** an actual orchestrator
  session (title "Baseline audit and team smoke", started via installed
  `opencode-cli.exe` 2.6.7 attached to the Desktop service) read the project
  rules and invoked four real read-only specialists through the real `subagent`
  tool (max three active, one level):
  - `upstream-guardian` — fresh upstream check matched the tracking record
    above;
  - `researcher` — pins/used `rf-glass` API presence/renderer patch necessity/
    audit warnings verified against local sources;
  - `qa` — actually re-ran all seven automated commands, all exit 0 (87 tests,
    0 vulnerabilities, 2 warnings);
  - `reviewer` — independent read-only safety/recovery/release-workflow review
    (findings below).
  The orchestrator verified their claims against files/commands, saved the
  ignored report `.agent/reports/baseline-audit.md` and finalized the audit
  state; no production code/docs/configs were modified by that session.
  Temporary session IDs/raw logs are kept only in ignored `.agent/`.
- **Permission probe (real runtime, 2026-12-27):** a separate `reviewer`
  session had no write/edit tool available; its harmless `gh --version` shell
  call was rejected with `permission.rejected: Blocked by configuration
  policy`. No probe file was created; no publication operation was attempted.
  Evidence: ignored `.agent/reports/permission-probe.md`.
- **Status labels:** `CONFIGURATION READY` (static config/roles/permissions/
  skills/commands/state/docs), `RUNTIME VERIFIED` (real orchestrator
  delegation and permission probe above) and `BASELINE VERIFIED` (fresh
  upstream/dependency research, QA checks, independent review) were achieved
  and are listed separately. Manual/owner-only scenarios remain unverified.

### Maximum-autonomy permissions verification (2026-12-27)

- Static: `opencode debug config` resolved `project_ask_rules = 0`,
  `policies = 35`; each of the 10 agents' ordered rules was evaluated with
  last-match semantics over read (`*.env`, `.env.probe`, source), edit, shell
  (`cargo test`, `git status/commit`, PowerShell/pwsh), `external_directory`,
  `webfetch` and `websearch`: no effective `ask` or unset outcome. OpenCode's
  immutable base `ask` entries for `*.env`/`*.env.*` are overridden by the
  later project `read * allow`. Read-only roles still resolve `edit src` and
  `edit tests` to `deny`; QA allows `tests/**` only; engineer allows
  `src/**`/`tests/**`; docs/release/upstream-guardian/designer stay bounded;
  orchestrator allows only the nine specialist subagent IDs.
- Policies: `git push origin main`, `gh release create`, `git reset --hard`,
  `git clean -fdx`, `rm -rf target`, `Remove-Item -Recurse -Force target`
  resolve to `deny`; `git status`, `git commit`, `git fetch`, `cargo test`,
  `powershell -Command Get-ChildItem` are not denied.
- Real runtime WITHOUT `--auto`: an orchestrator session ran
  `git status --short`, PowerShell `Get-ChildItem .agent\reports -Name`,
  `cargo --version`, read `.agent/reports/.env.probe` (`BASE_ENV_READ_OK`),
  wrote `.agent/reports/autonomy-probe.md` (`AUTONOMY_EDIT_OK`) and delegated
  to a real `researcher` subagent that read both probe files. All steps
  succeeded; the JSONL contains no `permission.asked`/`permission.rejected` or
  error events and the session exited 0 — no Allow confirmation appeared.
  Temporary logs/IDs remain only in ignored `.agent/reports/`.

### Baseline audit findings — status after pre-release hardening

Baseline findings recorded on 2026-12-27 (details in
`.agent/reports/baseline-audit.md`). All blocking/correctness findings are now
**fixed locally**; the remaining LOW items are **deferred with rationale**.
Workflow changes were locally validated and then exercised on GitHub; the
publish draft-URL check bug found on the first pre-clean run was fixed and the
clean-history CI and release runs then succeeded with a published `v0.1.0`
release (see final verification above; Stage B done).

**Fixed (verified by automated tests/review above):**

- **BLOCKER** — cross-instance `recovery::remove_all` on Restore/Discard could
  delete other live/dead instances' snapshots. Fixed: single-record
  identity-checked removal (`remove_record_checked`), no folder-wide deletion;
  covered by `tests/recovery.rs` multi-instance/discard/handoff isolation tests.
- **HIGH** — post-restore 900 ms snapshot gap and ignored write errors could
  lose restored text. Fixed: `handoff_restore` writes+flushes the new snapshot
  before removing the source; 2 s max-interval watchdog; `flush_recovery_sync`
  before every unsaved prompt; failures surfaced and retried; E2E real-process
  check forces a kill right after Restore.
- **HIGH** — silent recovery write failures. Fixed: `write_failed` /
  `cleanup_failed` tracked; status bar, unsaved prompt warning, and recovery
  dialog inline errors added (EN/RU).
- **MEDIUM** — release workflow job-level `contents: write` and persisted
  checkout credentials. Fixed: two-job split (`build` read-only with
  `persist-credentials: false`; `publish` write-only, no checkout, step-scoped
  token).
- **SUGGESTION** — unpinned `cargo-audit`. Fixed: pinned 0.23.0 in CI and local
  scripts (direct-binary version check).
- **SUGGESTION** — release tag not tied to `main`. Fixed: compare API
  `ahead`/`identical` + remote tag SHA check.
- **SUGGESTION** — weak `Cargo.lock` check and upload idempotency not verified.
  Fixed: tracked/diff/status/SHA-256 checks; draft verify → publish →
  post-publish verification; idempotent no-op for matching published release;
  fail-closed otherwise.
- **New finding fixed:** the previous `release.yml` was invalid YAML
  (here-string terminator at column 0 inside `run: |`).

**Deferred with rationale (documented in `docs/ARCHITECTURE.md` Known limits):**

- **LOW** — orphaned save temp files beside the target (after a crash before
  rename, a temp may hold the newest bytes). Auto-deleting sibling temps could
  delete legitimate newer data; recovery snapshots are the primary protection.
  Documented as a known limitation.
- **LOW** — saves are unbounded while reads are capped at 16 MiB. Refusing Save
  could block saving an open document and risk data loss; streaming/raised
  limit is a separate feature.
- **LOW** — atomic replace drops NTFS ACLs/ADS/hidden attributes/hard links and
  may drop file-level EFS encryption. Explicitly documented; EFS
  refusal/detection is a separate Windows behaviour change with its own tests.

### Real UI checks performed by the agent (historical)

Recorded earlier for the 0.1.0 implementation; not re-run during the baseline
audit or hardening task (manual checklist remains in the owner's local
`docs/MANUAL_TESTING.md`).
The new status-bar warnings and inline dialog error visuals are not part of
these captures.

- App launched standalone and with `RUSTYFILES_LOOK`; isolated configs used
  (`RUSTYPAD_CONFIG_DIR`) so user settings were not touched.
- Live `look.json` replacement tests: dark glass, light 112% Russian orange,
  Black, dark solid, Mica, Mica Alt, Acrylic, Solid, scaling 87/93/100/112/125,
  glass surface 10/90 and frost 20/90, Russian/English live switch.
- Fixed during testing: HyperGlass `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED`
  (GPUI renderer patch), transparent-material transition after glass
  (clear legacy accent policy first), light Mica rendered gray (sync DWM
  immersive dark-mode attribute with theme), look poll standalone skip.
- Text typed via window messages remained through live look/material changes;
  title modified marker and recovery snapshot updated.
- Menus (Russian Settings with Follow RustyFiles/local themes, About), unsaved
  dialog, recovery dialog captured and verified.
- Real materials over a colourful topmost test window: HyperGlass blurred and
  refracted the background; Mica/MicaAlt/Acrylic via DWM; Solid opaque; Black
  opaque pure black.

### Real isolated RustyFiles verification (historical; separate copy, isolated configs)

Using a copy of installed RustyFiles `1.3.5-nightly.20261225.g71619f2` under
`dist\test-addon\rustyfiles-copy` with `RUSTYFILES_CONFIG_DIR`,
`RUSTYFILES_ADDONS_MANIFEST` (local single-entry manifest), and
`RUSTYFILES_MULTI_INSTANCE=1`; main RustyFiles processes/settings were not
modified.

- Test copy wrote its own `look.json` under isolated `addons\`.
- **Install** through real Add-ons page using local manifest zip (`file` URL);
  package, SHA-256 and size verified by RustyFiles; extracted
  `addons\rustypad\0.1.0\rustypad.exe` + docs and `installed.json`.
- **Open** from card: launched installed exe with command line
  `--theme system --lang system` and `RUSTYFILES_LOOK`; rustypad inherited
  dark Mica palette (accent `#4CC2FF`) and live-updated.
- **Live follow through real RustyFiles UI** while rustypad ran: Light → fixed
  correct light Mica; Dark → dark Mica; Black → opaque pure black Solid; accent
  orange live; text size 100→125% live; window material Solid → HyperGlass live
  (glass blurred the RustyFiles window behind); also Mica/Acrylic selected
  earlier via look replacement.
- **Remove** while rustypad had unsaved typed text: RustyFiles ended rustypad
  process, deleted `addons\rustypad`, left isolated `rustypad-config` and
  recovery snapshot intact. Standalone relaunch offered "Unsaved text
  recovered"; Enter restored text into a new modified untitled document and
  recreated a snapshot.
- **Update (simulated local)**: manifest version changed 0.1.0→0.1.1 pointing
  to a copy of the same zip; after Refresh RustyFiles showed "New version
  0.1.1"; Update installed `0.1.1`, removed `0.1.0`, updated `installed.json`,
  kept rustypad config/recovery. This is a local update-mechanism simulation,
  not a real public version update.
- These earlier results predate the recovery hardening; the new
  `test-addon-lifecycle.bat` packages the Remove + local Update simulation
  flow with automated checks and a JSON report, but its full interactive flow
  has **not** yet been run end to end by an agent or owner.

### Not yet verified / remaining owner and manual items

Completed and verified (see "Public release, catalog and upstream verification"
and "Post-acceptance status" above): clean-history public CI and release (both
jobs, 4 assets), real `prepare-addon-entry.ps1` run (fixes `0635357` +
`073a5c4`) and final `addons-entry.json`/patch, catalog tests with the final
entry (13/13 at `f93bce69` and `c34d2e7c`; earlier 13/13 at `fc08c41`), public
HTTPS install/Open/live look/Remove/recovery restore, fresh upstream check at
`fc08c41`, PR #7018 merged 2026-12-27T21:05:44Z, rustypad listed as
experimental in upstream `addons.json` (24th of 25 at `b7be8850`), fresh
upstream check 2026-12-27 21:25–21:33 UTC, fresh upstream check 2026-12-27
21:48–21:51 UTC (identical `b7be8850`), and the uncommitted 0.2.0 working-tree
blocks A+B (2026-12-28: full `check.bat` passed with 128 local tests, 8 symlink
tests skipped, 8 live dialog scenarios, reviewer APPROVE — see "0.2.0 work in
progress" above).

Still remaining:

- **0.2.0 remaining (dialogs and save safety are implemented in the uncommitted
  working tree; see "0.2.0 work in progress" above):** run the 8 file-symlink
  tests on a symlink-capable machine or CI (Developer Mode/elevated; skipped
  locally with error 1314); live-test the RustyFiles picker when RustyFiles is
  not running, selecting an existing file through the picker, the real
  isolated `test-addon.bat` stand and the full lifecycle; bump the version and
  release; catalog update tooling (replace the existing `rustypad` entry
  instead of appending; new VirusTotal link; PR title style); then the planned
  "Everyday comfort" features. See `docs/ROADMAP.md`.
- Real version-to-version update through a second public release (only the
  earlier local same-bytes 0.1.0→0.1.1 manifest simulation and the
  `test-addon-lifecycle.bat` simulation exist; planned to test with 0.2.0).
- Full interactive run of `test-addon-lifecycle.bat` (owner clicks) — AST,
  helper checks and timeout-smoke cleanup are verified, but the real UI flow
  has not been run end to end by an agent or owner yet.
- Manual owner review: full checklist in the local `docs/MANUAL_TESTING.md`,
  including EN/RU recovery warnings and inline dialog errors (unit-tested only,
  not visually verified), Windows DPI 125%/150%, physical Cyrillic keyboard/IME,
  file Open/Save As dialogs, clipboard, drag/resize/snap, and each RustyFiles
  appearance control (click-through). For the unreleased 0.2.0 work the live
  checks already covered hook on/off, EN/RU labels, Save As/overwrite and
  Escape; still manual: RustyFiles not running, selecting an existing file in
  the RustyFiles picker, the isolated stand; save through a symbolic link with
  Developer Mode/admin (or CI), preserved permissions/ACL, read-only and
  dangling-link cases.
- Forced GPU failure and old-Windows material fallback at runtime (fallback
  logic unit-tested only; not tested on this Windows 11 26300 / RTX 3060
  machine).
- Optional: copy the public release's `release-metadata.json` plus the CI-built
  ZIP/`.sha256` into gitignored `dist\` if the owner wants `addon-check.bat`'s
  Stage B/C section to report PASS locally (it compares the metadata hash/size
  with `dist\rustypad-0.1.0-x64.zip`; the local-build ZIP differs).
- ARM64 build/package (not claimed); no code signing.

## Known limitations

- Single window/document; no tabs/find-replace/line numbers/recent files yet.
  0.1.0 is listed in RustyFiles; the 0.2.0 dialog/save-safety work is in
  progress in the uncommitted working tree, and these features are still
  planned and not implemented.
- UTF-8 only; 16 MB read cap; whole document in memory; saves are not capped
  at the 16 MiB read limit.
- Saving in the uncommitted 0.2.0 working tree resolves symbolic links and
  junctions and updates the target in place; existing Windows targets use
  `ReplaceFileW`, which locally verified preservation of creation time, DACL,
  ADS and hidden attributes. Hard links are broken by `ReplaceFileW` (other
  hard-link names keep the old content). EFS/encryption/compression/owner/SACL
  preservation is not claimed or tested; EFS detection is not implemented.
  Read-only targets (including targets behind a link) are refused. Resolution
  between the final re-check and `ReplaceFileW` remains a best-effort race.
  `same_file_path` compares existing paths by exact canonical final path
  (on-disk case and long name instead of 8.3 aliases; distinct files in
  case-sensitive folders stay distinct), treats differing existence as
  different, and falls back to ASCII-case-insensitive comparison only when
  both paths are missing or cannot be canonicalized (best-effort for those
  cases). 8 file-symlink tests skipped on this non-admin machine (error 1314)
  and still need a symlink-capable run. The 0.1.0 release itself still used
  temp+rename (replaced links, lost these attributes/streams).
- File dialogs in the uncommitted 0.2.0 working tree use COM
  `IFileOpenDialog`/`IFileSaveDialog`; RustyFiles' own picker appears only when
  the user's per-user RustyFiles integration hook is enabled (not a documented
  add-on API), otherwise the modern Windows dialog is shown. Live checks
  covered hook ON/OFF, EN/RU labels, Save As/overwrite, modality and Escape;
  not yet tested live: RustyFiles not running (picker-only `--pick`), selecting
  an existing file through the picker (automated click did not select;
  manual), the real isolated stand and full lifecycle. At startup rustypad
  clears `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE` and
  `RUSTYFILES_MULTI_INSTANCE` from its own environment so the picker reaches
  the normal RustyFiles session (`RUSTYFILES_LOOK` untouched). The 0.1.0
  release itself used legacy `comdlg32` dialogs, which the hook did not
  intercept.
- Orphaned sibling save temp files can remain after a forced termination before
  rename (left deliberately; may hold newest bytes) and are kept deliberately
  on `ReplaceFileW` errors 1175/1176/1177 because the message points to them;
  recovery snapshots are the primary protection.
- External document changes detected on save, not live-watched.
- Save As relies on Windows overwrite prompt for existing chosen paths.
- No single-instance lock; multiple processes are allowed. Recovery is
  multi-instance safe: each action touches only exact-identity record(s) of the
  current session / offered snapshot, never sibling, offered, corrupt, future
  or non-canonical files. Honest recovery limits:
  - up to ~900 ms of typing after a pause, or up to ~2 s during continuous
    typing, can be lost on forced termination (the 2 s watchdog is armed once
    per typing streak; no leading write on the first keystroke);
  - timer snapshots are written atomically without `sync_all` (weaker
    power-loss durability than document save); restore handoff and pre-prompt
    flushes use `sync_all`;
  - writes serialise the whole document to JSON synchronously on the UI thread
    (large 16 MiB documents may cause jank every ≤2 s; not benchmarked);
  - PID reuse, exit code 259, or access denied are treated as alive (snapshot
    not offered; never overwrites live data);
  - partial/corrupt/empty/future/mismatched dead-owner temp files are preserved
    indefinitely; corrupt/future/mismatched final snapshots are preserved;
  - startup stale-temp cleanup failure shows a warning until the next start;
  - a persistent delete failure can leave an extra/stale snapshot (warning
    shown; source data preserved);
  - a restore handoff write failure blocks restore until disk space/permissions
    are fixed (source snapshot kept);
  - a persistent source-removal failure after handoff can leave a duplicate
    snapshot (retried on the next successful snapshot write/clear).
- HyperGlass respects `rf-glass` behaviour: stays `Starting` while window is
  hidden/minimised/completely covered; starts when visible; falls back on error.
- No code signing; unsigned binaries.
- `gpui-component` pinned 1.1.0; vendored `gpui_renderer_d3d11` 0.3.0 one-line
  patch must be revisited on future GPUI updates.
- No generic RustyFiles API to hand a selected file to an add-on; documented
  File types path limitation (versioned path).
- No headless UI automation suite; real-process window-message script exists
  (`test-recovery-e2e.bat`) but does not replace manual GUI review.
- `release.yml` runs only on the clean-history public repo: CI run `52125419364`
  and Release run `52125424062` (both jobs) succeeded and `v0.1.0` is published
  with 4 assets. Do not full-rerun the release workflow after publishing and
  never delete the tag/release. Post-release commits on `main` (script fixes
  `0635357`, `073a5c4`, docs `2f50c1d`, `d674dd6` and the uncommitted 0.2.0
  working tree) are **not** in the tagged `v0.1.0` archive; local `main`
  (`d674dd6`) is 4 commits ahead of `origin` (`31ceda6`, not pushed).
- A real version-to-version update through a second public release is not
  tested; only the local same-bytes 0.1.0→0.1.1 manifest simulation exists.
- Upstream `main` moves fast and the catalog now has 25 entries at verified
  `b7be8850` (rustypad 24th, last `dockplay`). For the next catalog update,
  re-fetch `main`, replace the existing `rustypad` entry (new version, URL,
  SHA-256, size; `prepare-addon-entry.ps1` currently appends and needs an
  update/replace mode), include the new VirusTotal link in the PR, and rerun
  the catalog tests.
- Maintainer follow-ups (not in 0.1.0): symbolic-link handling and
  `ReplaceFileW` permission preservation with regression tests, and RustyFiles
  picker parity via COM `IFileOpenDialog`/`IFileSaveDialog`, are implemented in
  the uncommitted 0.2.0 working tree (2026-12-28; see "0.2.0 work in progress"
  above). They are not yet in any release or catalog entry; the 8 file-symlink
  tests still need a symlink-capable/CI run; EFS/owner/SACL preservation is not
  claimed.
- `docs/addons-entry.template.json` and `docs/upstream-addons.patch.template`
  are kept only because `addon-check.ps1` requires the files; they are
  historical placeholders and must not be submitted (the generated artifacts
  live in gitignored `dist\`).
- Agent system (OpenCode V2): permissions/policies are real runtime controls
  (now maximum autonomy: shell runs non-denied local commands without prompts)
  but **not a complete sandbox** — scripts/APIs/unanticipated syntax can
  potentially bypass shell-pattern denies; write scopes are static per agent;
  Upstream Guardian/Designer stay read-only only by orchestrator assignment +
  prompt; three-child concurrency is a soft policy (no hard runtime
  concurrency/token/cost limit); subagents stop when Desktop closes and are not
  resumed automatically; existing sessions keep their stored agent/model unless
  switched or recreated.
- Residual doc note: two agent role prompts (`.opencode/agents/orchestrator.md`
  and `.opencode/agents/release.md`) still contain older wording about the
  recovery `remove_all` concern / two-action list. Agent prompts are outside
  the docs write scope; a separate owner-approved system task should refresh
  them.

## Next tasks

1. **0.2.0 work (in progress; owner unfroze after acceptance):**
   - **RustyFiles-style file dialogs — implemented in the uncommitted working
     tree (2026-12-28).** COM `IFileOpenDialog`/`IFileSaveDialog` on a dedicated
     STA thread with owner HWND, localized title/filters, initial folder/name
     and overwrite prompt; RustyFiles' picker appears when its per-user
     integration hook is enabled, modern Windows dialog otherwise; startup
     clears `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`,
     `RUSTYFILES_MULTI_INSTANCE` (leaves `RUSTYFILES_LOOK`). Live checks
     covered hook ON/OFF, EN/RU labels, Save As/overwrite, modality/Escape (see
     "0.2.0 work in progress"). Remaining: live-test RustyFiles not running
     (picker-only `--pick`), selecting an existing file through the picker
     (manual), the isolated stand and full lifecycle; commit the changes; it is
     still not a documented add-on API.
   - **Save safety (maintainer request) — implemented in the uncommitted working
     tree (2026-12-28).** Link/junction resolution updating the target,
     `ReplaceFileW` for existing Windows files, retarget conflict, dangling
     link policy, read-only target through a link, symlink loop, error mapping
     1175–1177 with kept temp and honest messages (temp path shown without the
     `\\?\`/`\\?\UNC\` prefix via `display_path`; wording "temporary file" /
     "во временном файле"). Existing paths compared by exact canonical final
     path, ASCII-case-insensitive fallback only for missing/unresolvable paths.
     Full `check.bat` passed on 2026-12-28: 128 tests total; 8 file-symlink
     tests skipped on this non-admin machine (error 1314) — run them on CI or
     a symlink-capable machine (Developer Mode/elevated). EFS/owner/SACL
     preservation is not claimed; the link-swap race is best-effort. Reviewer
     verdict: APPROVE (no BLOCKER/HIGH/MEDIUM), LOW fixes applied; residual
     risk: symlink tests could not execute locally.
   - **Version, commit, release, catalog update (pending):** bump `Cargo.toml`
     (still `0.1.0`), commit the working tree on `main`, tag `vX.Y.Z` and let
     CI build/publish; update `scripts/prepare-addon-entry.ps1` (currently
     appends the entry) to replace the existing `rustypad` entry with the new
     version/URL/SHA-256/size and regenerate the patch against current upstream
     `main`; include the new VirusTotal scan link in the PR; PR title per
     `docs/addons.md` style (e.g. "rustypad in the add-on list is 0.2.0");
     rerun upstream catalog tests; verify a real version-to-version update from
     0.1.0 in an isolated stand.
   - **Then** the planned 0.2.0 "Everyday comfort" features (tabs,
     find/replace, line numbers, recent files, font selection, drag and drop,
     larger files — see `docs/ROADMAP.md`); optional `locales` later.
2. **Owner manual checks (local):** complete the local `docs/MANUAL_TESTING.md`
   checklist — including the new 0.2.0 dialog checks (hook ON/OFF, Open/Save
   As/overwrite/cancel, RustyFiles not running, Russian UI) and symbolic-link/
   Developer Mode save checks — plus EN/RU recovery warnings and inline dialog
   errors, Windows DPI 125%/150%, physical Cyrillic/IME, clipboard,
   drag/resize/snap, each RustyFiles appearance control; optionally run the
   full `test-addon-lifecycle.bat` flow (remember **Not Now / Escape** when the
   kept snapshot dialog appears; review `dist\test-addon\lifecycle-report.json`)
   and `test-recovery-e2e.bat`.
3. **Release hygiene:** keep `v0.1.0` tag/release immutable; never delete it or
   full-rerun `release.yml` after publishing. For 0.2.0 (or any future
   version), bump `Cargo.toml`, commit on `main`, tag `vX.Y.Z`, and let CI
   build and publish; then update the existing catalog entry (replace, not
   append), include the new VirusTotal link, and verify a real
   version-to-version update from 0.1.0 in an isolated stand. Agents never push,
   open/interact with upstream PRs, or contact the maintainer; the owner alone
   performs external publication.
4. **Optional local report:** copy the public release's
   `release-metadata.json` and CI-built ZIP/`.sha256` into gitignored `dist\`
   and run `addon-check.bat` for a local Stage B/C report; do not commit
   `dist\`.
