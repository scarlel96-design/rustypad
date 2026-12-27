---
name: rustyfiles-upstream
description: Verify RustyFiles add-on rules, look.json, CLI and catalog compatibility against verified upstream sources before integration, UI, packaging or release changes.
---

# RustyFiles upstream and add-on contract

Use before integration, look/theme/material, CLI, packaging, catalog or release
work. The detailed researched state lives in `docs/INTEGRATION.md`,
`docs/UPSTREAM_TRACKING.md` and `docs/ADDON_COMPLIANCE.md`.

## Verified baseline (fresh check 2026-12-27 21:48–21:51 UTC; earlier checks 21:25–21:33 UTC and previous full audit ~15:40 UTC)

- Repository: <https://github.com/gelenmedya/rustyfiles> (`main`).
- **Latest fresh check (2026-12-27 21:48–21:51 UTC, for 0.2.0 dialog work):**
  `main` was **identical** to `b7be8850e69ed6e1def58d20178dfd16e7b3a38d`
  (zero commits since the 21:25–21:33 UTC check); `docs/addons.md` unchanged
  since `52ab3c6cf3e7badd11a17d3c54483bbd83ff5f72`; releases unchanged
  (`v1.3.4` stable, `v1.3.5-beta.2` prerelease); no add-on contract or dialog
  API changes; no mandatory adaptation; picker hook behavior re-confirmed in
  source.
- **Freshly verified `main`:** `b7be8850e69ed6e1def58d20178dfd16e7b3a38d`
  (2026-12-27T21:26:12Z; `main` moved during the check from `471d0a4c`
  (21:03:35Z) through `64eaca6e`). **187 commits ahead** of the `fc08c41`
  audit (compare payload capped at 250 commits / 240 files).
- Pinned dependency / audited baseline: `d8a815dac73a374ae00fd76a747cae0e1d870ca8`
  (unchanged).
- Earlier verified `main` checkpoints: `9a1166957b35c23dea776cad9b525fff773bba34`,
  `11c2033d1ac856f548b64429a601d7ed9e0a987b`,
  `fc08c41c8be38840b4b6d126bbd736be5b518769` (full audit, 577 ahead of
  `11c2033`), `f93bce69c831abe3babf22aa9fc613f9701aeb69`,
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c` (catalog tests),
  `f7e915ac076660c0ea38ae698cee5f5c40cafa46` (PR #7018 head), `c4f5c954`
  (PR #7018 merge), `471d0a4c` (maintainer formatting commit), `64eaca6e`.
- **PR #7018 merged and listed:** PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) ("Add rustypad to
  the add-on catalog", author `thebefast6239`, head `f7e915ac`; only
  `addons.json`, +27/-0) merged by maintainer `gelenmedya` on
  2026-12-27T21:05:44Z, merge commit
  `c4f5c9542496a844658bcefc757f35142ab2d3de`. Maintainer commit `471d0a4c`
  ("rustypad's list entry is written like the others") reformatted only
  whitespace (6→2 spaces) and wrote `'` instead of `\u0027`; parsed JSON of the
  entry equals the generated entry (key order identical). `rustypad` 0.1.0 is
  listed as a community add-on marked **experimental** (like every new
  community add-on): version 0.1.0, license MIT, `by: community`, author
  thebefast6239, `experimental: true`, release URL, SHA-256 `d1d6b8dc…880bd`,
  size 6528740, icon + 4 screenshots, no `uninstall`, no `locales`.
- **Catalog at `b7be8850`:** `addons.json` has **25 entries**; `rustypad` is
  24th (0-based index 23), 25th/last is `dockplay` (PR #6876, added after
  rustypad). Earlier: `fc08c41` 21 entries (last `obriva`; new `rustysweep`,
  `rfglide`, `obriva`); `f93bce69`/`c34d2e7c` 23 entries (last `rusty-rdc`; new
  `mrpicker`, `rusty-rdc`).
- **Official requirements:** `docs/addons.md` is **unchanged since
  `52ab3c6cf3e7badd11a17d3c54483bbd83ff5f72`** (2026-12-27T05:35:46Z; adds the
  optional `locales` map — localized `summary`/`description`/`usage`, missing
  fields fall back to English). Rules 1–7 unchanged. Confirmed at `b7be8850`:
  lines 36–38 require source review + CI ZIP SHA-256 + **VirusTotal scan**
  before a new entry/update; update = newer `version` + new files (~line 155);
  PR title style example (~line 166): "MyAddon in the add-on list is 0.2.0".
- **Maintainer feedback (PR #7018):** reviewed source at `v0.1.0` (disk,
  registry, network, CLI, release workflow): does what description says, no
  network connection, registry read-only, vendored renderer differs in only the
  single line, ZIP hash matches GitHub's. Requested the VirusTotal link
  (supplied:
  <https://www.virustotal.com/gui/file/d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd>;
  scan showed no detections). For the next version: resolve symbolic links
  before saving (update the link target, don't replace the link) and preserve
  hand-set permissions (`ReplaceFileW` for existing files), with regression
  tests (owner committed). Both items are **implemented in the uncommitted
  0.2.0 working tree (2026-12-28, unreleased; version still 0.1.0; full
  `check.bat` passed with 128 tests; 8 file-symlink tests skipped on the
  non-admin machine — see `docs/PROJECT_STATUS.md`)**. Next catalog update
  still pending: change
  `version`, release link, SHA-256 and size in the entry; put the new
  VirusTotal link in the PR; PR title style per `docs/addons.md`. Discord
  invite (owner-only optional; agents do not contact).
- **Since `fc08c41`:** contract paths unchanged: `docs/addons.md`, `addons.rs`,
  `addon_look.rs`, `rf-glass`, `rf-dialog`, `picker.rs`, `dialog_reg.rs`;
  `addons_page.rs` only a 3-line hypersnip settings-search fix. Compare
  `4955ea3e…471d0a4c`: 22 commits / 24 files (catalog `f7e915ac`, `c4f5c954`,
  `471d0a4c`; 19 non-catalog commits / 23 files); then `64eaca6e` + `b7be8850`
  appended `dockplay`. Launch contract unchanged: `<exe> --theme <...> --lang
  <...>` + env `RUSTYFILES_LOOK` only; **no dialog env var or dialog API**.
- No new public release: latest stable `v1.3.4` (2026-12-24), latest prerelease
  `v1.3.5-beta.2` (2026-12-26), workspace version `1.3.5-beta.2`; `rf-gpui`
  pin unchanged (`99997d0a...`). Installed isolated test copy reported
  `1.3.5-nightly.20261225.g71619f2`; installed main copy later observed as
  `1.3.5-nightly.20261227.ga6a400d`. `crates/rf-glass/src/engine.rs` changed
  +63/-7 since `11c2033` (commits `b9a34a3d`, `4f77a19a`, `ff20b630`: Windows
  10/Dock glass internals; earlier `02f75c00` Windows 10 capture re-exclusion
  fix); no public API change and not in rustypad's pinned `rf-glass` rev — keep
  `d8a815d` (evaluate only in an explicit dependency update task).
- Add-on lifecycle verified at `11c2033` and contract re-confirmed at `fc08c41`:
  Remove (`addons_page.rs:786-858` at `11c2033`) waits up to ~3 s polling
  `running_in` for processes from the add-on folder (no close request/
  `WM_CLOSE`), then `crates/rf-win/src/folder_procs.rs:43-61` `end_in` calls
  `TerminateProcess(handle, 1)`, then `addons::remove` deletes the add-on folder
  only; `uninstall` runs only if the field starts with `--`. Update
  (`addons.rs:926-998`, `addons_page.rs:572-618`) does **not** stop/kill a
  running old generic add-on (`install_blocking` only special-cases
  hyperdrive/hyperdownload/hypersnip); it installs the new version beside the
  old one and best-effort removes the old folder (a running old process keeps
  its folder until closed). Settings/recovery live outside the add-on folder.
- Catalog test constraints at `fc08c41`: `every_listed_add_on_names_a_logo…`
  requires an `https://` icon; `who_made_an_addon` requires `by: community` +
  `author`; search test asserts "hyper" returns exactly
  hyperdownload/hyperdrive/hypertask/hypersnip (rustypad safe);
  `every_listed_add_on_locale…` only applies when `locales` is present (absent
  for rustypad). Catalog tests with the FINAL regenerated rustypad entry and
  patch passed 13/13 at `f93bce69` and `c34d2e7c` (2889 filtered at
  `f93bce69`, 2892 at `c34d2e7c`; `who_made_an_addon` 1 passed at both); an
  earlier wording revision also passed 13/13 at `fc08c41` (2879 filtered;
  historical). No mandatory adaptation for rustypad 0.1.0. The entry was merged
  via PR #7018; rerun these tests with the updated entry for the next version.
- Upstream `Cargo.toml` pins GPUI crates from `rf-gpui` rev
  `99997d0a547bdcf5295c26cd5b29f4f0e21166e0` (unchanged); rustypad uses crates.io
  GPUI 0.3.0 + gpui-component 1.1.0 + one-line vendor renderer patch.
- Always compare fresh upstream state before relying on these facts.

## RustyFiles' own Open/Save picker (file dialog research, 2026-12-27/28)

- Not a documented add-on API (`docs/addons.md` has no dialog/IPC contract), but
  real behavior: `crates/rf-dialog` builds `rustyfiles_dialog.dll`, registered
  per-user (HKCU) as a COM server for `FileOpenDialog`
  `{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}` and `FileSaveDialog`
  `{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}` (`crates/rf-win/src/dialog_reg.rs`,
  `crates/rf-dialog/src/{lib,ipc,proto}.rs`). The DLL wraps
  `IFileOpenDialog`/`IFileSaveDialog`; on `Show()` it sends JSON over a named
  pipe to `rustyfiles.exe --pick <pipe>`, which opens the picker in
  `crates/rf-app/src/picker.rs` (normal RustyFiles Workspace window with tabs,
  file list, preview, file-name box, filter, Select/Save/Cancel).
- Setting "rustyfiles in Open / Save dialogs" is default on for fresh installs
  (`set_file_dialogs`); bypasses for some built-in apps, a user list,
  `RUSTYFILES_WINDOWS_DIALOG=1`, and 32-bit/elevated apps. Stable copy under
  `%LOCALAPPDATA%\rustyfiles-dialog\` + sidecar `rustyfiles-exe.txt`.
- Works for any app using modern COM common dialogs
  `IFileOpenDialog`/`IFileSaveDialog` (e.g. `windows` crate or GPUI
  `cx.prompt_for_paths`/`prompt_for_new_path`; `gpui_platform_windows` 0.3.0
  uses those COM classes). RustyNotes (`nilcasane/rustynotes`) and Quick Share
  (`ilryz/rfquickshare`) use that route; RustyNotes clears
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`, `RUSTYFILES_MULTI_INSTANCE`
  in its own process so the spawned picker reaches the normal RustyFiles
  session (isolated-stand env caveat).
- rustypad 0.1.0 `src/file_dialog.rs` used legacy `comdlg32`
  `GetOpenFileNameW`/`GetSaveFileNameW` — not intercepted, so the standard
  Windows dialog appeared. **Implemented in the uncommitted 0.2.0 working tree
  (2026-12-28):** `src/file_dialog.rs` uses COM
  `IFileOpenDialog`/`IFileSaveDialog` (STA thread, owner HWND, localized
  title/filter, initial folder/name, overwrite prompt;
  `Win32_UI_Shell_Common` added, `Win32_UI_Controls_Dialogs` removed; no new
  dependencies, `Cargo.lock` unchanged) so the picker appears when the user's
  per-user RustyFiles integration hook is enabled and the standard modern
  Windows dialog otherwise. `app::run` calls
  `file_dialog::use_default_picker_session` once before threads start; it
  clears inherited `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE` and
  `RUSTYFILES_MULTI_INSTANCE` (same environment approach as RustyNotes main
  `73d54b1088accca41f5e49a50deecf7e6ac27d46`) so the picker reaches the normal
  RustyFiles session, leaving `RUSTYFILES_LOOK` untouched. Live checks
  2026-12-28 (isolated `RUSTYPAD_CONFIG_DIR`): 8 scenarios passed — hook ON
  Open EN/RU + Save As EN showed the RustyFiles picker in the running RustyFiles
  session; hook OFF (`RUSTYFILES_WINDOWS_DIALOG=1` Open EN/RU + Save As EN,
  `RUSTYFILES_DIALOG_OFF=1` Open) and isolated vars set showed the modern
  Windows `#32770` dialog or still reached the normal RustyFiles session;
  owner disabled while modal, Escape closed, owner re-enabled, app alive;
  Save As `copy.txt` and overwrite prompt on `note.txt` worked; Russian title
  `Открыть`/filter `Текстовые файлы (...)` confirmed. Still not tested live:
  RustyFiles not running (`--pick`), selecting an existing file in the picker
  (automated click did not select; manual), isolated stand, full lifecycle.
  Old note claiming `IFileDialog` was blocked on the dev Windows 11 build was
  a test-harness artifact (picker opens in a separate RustyFiles process).
  Still **not a documented add-on API**.
- Open upstream PRs #7013 "Open and Save windows go along…" (and #6991/#7010)
  are NOT merged; they steer the standard Windows dialog's folder, not replace
  it, and are not add-on APIs.

## Source priority

- Publication/publication rules: official `docs/addons.md` → current
  `addons.json` shape → official maintainer instructions → compatible add-ons
  (HyperTask, RustyWallpaper, RustyGroups, RustyNotes, etc.).
- Actual behavior: source of the relevant RustyFiles version → real testing →
  that version's docs → compatible examples.
- Dependency APIs: exact used-version sources → version docs → official
  examples → model memory only as a hint.
- Distinguish latest `main`, latest stable release, installed version, tested
  version and pinned dependency version. Never assume `main` is compatible
  with the installed RustyFiles.

## Official add-on rules (from docs/addons.md)

1. Public source in its own repository under an open licence named in the list
   entry (`MIT` for rustypad).
2. Built by public CI from a `vX.Y.Z` tag and attached to that tag's GitHub
   Release by `github-actions[bot]`, never uploaded by hand.
3. Catalog entry pins zip URL, SHA-256 and exact size; RustyFiles refuses a
   differing download.
4. No surprises: no self-update past pinned version, no autostart unless the
   user enables it, admin rights only on demand, no network beyond the
   description (rustypad has no network code).
5. Undoes itself: an `uninstall` argument is required only if the add-on
   changes anything outside its own folder/settings. rustypad changes nothing
   there, so it must not invent one.
6. `look.json`: follow theme/colours, accent, interface font, text size,
   language with English fallback, material Mica/Mica Alt/Acrylic/Solid/glass
   (HyperGlass), at start and live.
7. Tried: PR states what was tried and what was not (Windows version etc.).

## Runtime contract to preserve

- Package: one ZIP per architecture, `<id>.exe` at ZIP root, other runtime files
  beside it; rustypad ships `rustypad.exe`, `README.md`, `LICENSE`,
  `THIRD_PARTY_NOTICES.md`; never source, debug files, `target/`, logs, tests,
  settings.
- Installed location: `%LOCALAPPDATA%\rustyfiles-addons\<id>\<version>\` or
  `<config dir>\addons\<id>\<version>\` with `installed.json`; settings/data
  stay outside (`%APPDATA%\rustypad`, `%LOCALAPPDATA%\rustypad\recovery`).
- Launch: RustyFiles passes `--theme <system|light|dark|black> --lang <code>`
  and env `RUSTYFILES_LOOK` pointing at `<add-ons folder>\look.json`. Unknown
  arguments must be accepted quietly. Standalone lookup: two folders above the
  exe folder for `look.json`, else system theme/Solid.
- `look.json` v1: `version`, `theme`, `theme_setting`, `language`, `accent`,
  `font`, `text_percent`, `material`, `glass` (`frost`, `tint`, `refraction`,
  `saturation`, `surface`), `colors` (16 semantic entries; `#RRGGBB` /
  `#RRGGBBAA`). Written whole and atomically replaced; read/retry and keep last
  valid look on missing/empty/corrupt/future-version files.
- Catalog entry optional `locales` map (added upstream 2026-12-27): localized
  `summary`/`description`/`usage` keyed by language code, missing fields fall
  back to English; rustypad 0.1.0 entry uses English only (optional later).
- HyperGlass: `rf-glass` as a git dependency pinned to an audited RustyFiles
  commit; `attach(hwnd, dark)`, `set_look(LookParams)`, keep Mica while
  Starting, transparent GPUI window when Running, Acrylic/Solid fallback on
  failure.
- Upstream limitation: no generic add-on API to open the selected file; File
  types rule stores absolute versioned exe paths. Do not invent context-menu
  or registry integration.
- Catalog test: run `cargo test -p rf-app --lib addons_page --locked` in a
  separate RustyFiles copy with the final entry applied to `addons.json`.
- Catalog listing/update: `rustypad` 0.1.0 is listed (community, experimental).
  For a new version, **replace** the existing `rustypad` entry in `addons.json`
  (new `version`, release URL, SHA-256, size) — never append a duplicate;
  `scripts/prepare-addon-entry.ps1` currently appends and needs a
  replace-entry mode. The PR must include a new VirusTotal scan link for the
  new ZIP, use the `docs/addons.md` PR title style (e.g. "rustypad in the
  add-on list is 0.2.0"), and rerun catalog tests. Upstream `main` moves fast;
  always re-fetch and re-verify before relying on these facts.

## Fresh-check workflow

1. Fetch actual `main` commit + latest release (GitHub API/raw sources).
2. Compare to last verified commit/date in `docs/UPSTREAM_TRACKING.md`; inspect
   changed files relevant to add-ons/look/CLI/rf-glass/GPUI notes.
3. Check `docs/addons.md` and `addons.json` shape, not just code commits.
4. If network/source is unavailable, say so and keep the previous verified
   date; do not guess.
5. Report: verified commit + date, sources, confirmed changes, impact on
   rustypad, recommendations, risks, uncertainties, required tests.
6. Never modify RustyFiles, contact the maintainer, push, tag or open PRs from
   an agent session.
