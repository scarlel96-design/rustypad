# Upstream tracking — RustyFiles and dependency contracts

This is the compact record of the last **actually verified** upstream state
relevant to rustypad. It is not a full commit history. Update it only after a
real check, keep the date truthful, and record sources. Detailed integration
research lives in `docs/INTEGRATION.md`; compliance status in
`docs/ADDON_COMPLIANCE.md`.

## Last verified check

- **Checked on:** 2026-12-27 21:48–21:51 UTC (fresh check for the 0.2.0 dialog
  work; GitHub API/raw sources): `main` was **identical** to the 21:25–21:33 UTC
  state (`b7be8850e69ed6e1def58d20178dfd16e7b3a38d`, zero commits since),
  `docs/addons.md` unchanged since `52ab3c6cf3e7badd11a17d3c54483bbd83ff5f72`,
  releases unchanged (`v1.3.4` stable, `v1.3.5-beta.2` prerelease), no add-on
  contract or dialog API changes, no mandatory adaptation; picker hook behavior
  re-confirmed in source. Earlier checks: 2026-12-27 21:25–21:33 UTC (after
  catalog acceptance) and 2026-12-27 ~15:40 UTC (previous full audit).
- **Repository:** <https://github.com/gelenmedya/rustyfiles> (`main`).
- **Verified `main`:** `b7be8850e69ed6e1def58d20178dfd16e7b3a38d`
  (2026-12-27T21:26:12Z; unchanged at 21:48–21:51 UTC; `main` had moved during
  the earlier check from `471d0a4c` (21:03:35Z) through `64eaca6e`). **187
  commits ahead** of the `fc08c41` audit (compare payload capped at 250 commits
  / 240 files).
- **Pinned dependency / audited baseline:**
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8` (2026-12-27T01:08:44Z) —
  unchanged; rustypad keeps this `rf-glass` pin.
- **Earlier verified `main` checkpoints:** `9a1166957b35c23dea776cad9b525fff773bba34`
  (03:05:41Z), `11c2033d1ac856f548b64429a601d7ed9e0a987b` (03:57:10Z),
  `fc08c41c8be38840b4b6d126bbd736be5b518769` (15:08:20Z, full audit, 577
  ahead of `11c2033`), `f93bce69c831abe3babf22aa9fc613f9701aeb69`,
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c` (catalog tests),
  `f7e915ac076660c0ea38ae698cee5f5c40cafa46` (PR #7018 head), `c4f5c954`
  (PR #7018 merge), `471d0a4c` (maintainer formatting commit), `64eaca6e`.
- **Latest published GitHub Release:** `v1.3.4` (published 2026-12-24T18:21:28Z)
  — unchanged; latest prerelease `v1.3.5-beta.2`
  (2026-12-26T19:15:55Z); workspace version on `main` is `1.3.5-beta.2`.
- **Installed RustyFiles:** isolated test copy used for verification
  `1.3.5-nightly.20261225.g71619f2`; installed main copy later observed as
  `1.3.5-nightly.20261227.ga6a400d` (main RustyFiles settings never modified by
  rustypad work).
- **Look contract version:** `look.json` layout `version: 1` — unchanged.
- **Official requirements:** <https://github.com/gelenmedya/rustyfiles/blob/main/docs/addons.md>
  — **unchanged since `52ab3c6cf3e7badd11a17d3c54483bbd83ff5f72`**
  (2026-12-27T05:35:46Z; adds the optional `locales` map — localized
  `summary`/`description`/`usage`, missing fields fall back to English).
  Confirmed at `b7be8850`: rules 1–7 unchanged; lines 36–38 require source
  review + CI ZIP SHA-256 + a VirusTotal scan before a new entry/update (new
  community add-ons are marked experimental); an update is a newer `version`
  with new files (~line 155); PR title style example (~line 166):
  "MyAddon in the add-on list is 0.2.0". Entry requirements unchanged.
- **Catalog at `b7be8850`:**
  <https://github.com/gelenmedya/rustyfiles/blob/main/addons.json> — schema
  unchanged, **25 entries**, `rustypad` is **24th** (0-based index 23),
  25th/last is `dockplay` (PR #6876, merged after rustypad). Earlier history:
  `fc08c41` had 21 entries (last `obriva`; new `rustysweep`, `rfglide`,
  `obriva`), `f93bce69`/`c34d2e7c` had 23 (last `rusty-rdc`; new `mrpicker`,
  `rusty-rdc`).

## Catalog acceptance and follow-up (2026-12-27)

- **PR merged and listed:** PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) ("Add rustypad to
  the add-on catalog", author `thebefast6239`, head `f7e915ac`; 1 file
  `addons.json`, +27/-0) was merged by maintainer `gelenmedya` on
  2026-12-27T21:05:44Z, merge commit
  `c4f5c9542496a844658bcefc757f35142ab2d3de`. Maintainer commit `471d0a4c`
  ("rustypad's list entry is written like the others", 21:03:35Z) reformatted
  only whitespace (6→2 spaces) and replaced `\u0027` with `'`; parsed JSON of
  the entry equals the generated entry (key order identical); no semantic
  changes. rustypad 0.1.0 is listed with `experimental: true` (like every new
  community add-on), `version` 0.1.0, MIT, community, author thebefast6239,
  release URL, SHA-256 `d1d6b8dc…880bd`, size 6528740, icon + 4 screenshots, no
  `uninstall`, no `locales`.
- **Maintainer review (PR #7018 comments):** read the source at `v0.1.0`
  (disk, registry, network, CLI, release workflow) — it does what the
  description says, no network connection, registry read-only, vendored
  renderer differs in only the single line, ZIP hash matches GitHub's.
  Requested the VirusTotal scan link required by `docs/addons.md` (supplied by
  the owner:
  <https://www.virustotal.com/gui/file/d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd>;
  scan showed no detections). Requested for the next version: resolve symbolic
  links before saving and preserve hand-set permissions (`ReplaceFileW` for an
  existing file; the owner committed to this with regression tests). For the
  next catalog update: change `version`, release link, SHA-256 and size in the
  entry and put the new VirusTotal link in the pull request; PR title style as
  in `docs/addons.md`. Invited contributors to
  <https://discord.gg/rustyfiles> (owner-only optional; agents do not contact).
- **Catalog tests before merge** with the final regenerated entry in temp
  shallow clones: at `f93bce69` and `c34d2e7c`,
  `cargo test -p rf-app --lib addons_page --locked` exited 0 — **13 passed,
  0 failed, 0 ignored** (2889 filtered at `f93bce69`, compile 10m45s; 2892 at
  `c34d2e7c`); `who_made_an_addon` 1 passed at both; earlier 13/13 at
  `fc08c41` (historical). After the merge the entry is part of upstream, so
  these tests now run against the real entry upstream; rerun for the next
  update.
- **Since last audit (`fc08c41`):** 187 commits ahead at `b7be8850`. Contract
  paths unchanged: `docs/addons.md`, `addons.rs`, `addon_look.rs`, `rf-glass`,
  `rf-dialog`, `picker.rs`, `dialog_reg.rs`; `addons_page.rs` has only a
  3-line hypersnip settings-search fix. Compare `4955ea3e…471d0a4c`: 22
  commits / 24 files (catalog: `f7e915ac`, `c4f5c954`, `471d0a4c`; 19
  non-catalog commits / 23 files); then `64eaca6e` + `b7be8850` appended
  `dockplay`. Launch contract unchanged: `<exe> --theme <...> --lang <...>`
  plus env `RUSTYFILES_LOOK` only; **no dialog env var or dialog API**.

## File dialog integration research (2026-12-27/28; not an add-on API)

- RustyFiles' own Open/Save picker ("Open / Save dialog of other apps") is
  implemented in `crates/rf-app/src/picker.rs`: a normal RustyFiles Workspace
  window (tabs, file list, preview, bottom "File name" box, filter, Select/
  Save, Cancel).
- Mechanism: `crates/rf-dialog` builds `rustyfiles_dialog.dll`, registered
  per-user (HKCU) as a COM server for `FileOpenDialog`
  `{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}` and `FileSaveDialog`
  `{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}` (`crates/rf-win/src/dialog_reg.rs`,
  `crates/rf-dialog/src/lib.rs`, `ipc.rs`, `proto.rs`). The DLL implements
  `IFileOpenDialog`/`IFileSaveDialog` wrappers and on `Show()` sends JSON over a
  named pipe to `rustyfiles.exe --pick <pipe>`. Setting "rustyfiles in Open /
  Save dialogs" (default on for fresh installs; `set_file_dialogs`); bypassed
  for some built-in apps, a user list, `RUSTYFILES_WINDOWS_DIALOG=1`, and
  32-bit/elevated apps. Stable copy under
  `%LOCALAPPDATA%\rustyfiles-dialog\` plus sidecar `rustyfiles-exe.txt`.
- This is **not a documented add-on API** (`docs/addons.md` has no dialog/IPC
  contract; add-ons get only `--theme`, `--lang`, `RUSTYFILES_LOOK`), but it
  works automatically for any app that uses the modern COM common dialogs
  `IFileOpenDialog`/`IFileSaveDialog` (for example via the `windows` crate or
  GPUI `cx.prompt_for_paths`/`prompt_for_new_path`; `gpui_platform_windows`
  0.3.0 uses those COM classes).
- rustypad 0.1.0 `src/file_dialog.rs` used legacy
  `GetOpenFileNameW`/`GetSaveFileNameW` (`comdlg32`), which the hook did not
  intercept, so the standard Windows dialog appeared. **Implemented in the
  uncommitted 0.2.0 working tree (2026-12-28):** `src/file_dialog.rs` now uses
  COM `IFileOpenDialog`/`IFileSaveDialog` (dedicated STA thread, owner HWND,
  localized title/filter, initial folder/name, overwrite prompt;
  `Win32_UI_Shell_Common` added; `windows` 0.62.2 unchanged, `Cargo.lock`
  unchanged, no new dependencies), so the RustyFiles picker appears when the
  user's RustyFiles integration is enabled and the modern Windows dialog
  otherwise. `app::run` once calls `file_dialog::use_default_picker_session`,
  which removes inherited `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE` and
  `RUSTYFILES_MULTI_INSTANCE` (the same environment clearing RustyNotes
  `nilcasane/rustynotes` main `73d54b1088accca41f5e49a50deecf7e6ac27d46` does
  in its own process; the spawned picker then reaches the normal RustyFiles
  session) and leaves `RUSTYFILES_LOOK` untouched. Other community add-ons
  using GPUI `prompt_for_paths`/`prompt_for_new_path` get the picker too
  (Quick Share `ilryz/rfquickshare` uses `cx.prompt_for_paths`).
- Live verification (2026-12-28, isolated `RUSTYPAD_CONFIG_DIR`, screenshots
  in ignored `.agent/reports/live-dialog-*.png`): 8 scenarios passed — hook ON
  Open EN/RU + Save As EN opened the RustyFiles picker in the running
  RustyFiles session (new GPUI window in the RustyFiles PID); hook OFF
  (`RUSTYFILES_WINDOWS_DIALOG=1` Open EN/RU + Save As EN, `RUSTYFILES_DIALOG_OFF=1`
  Open) and with `RUSTYFILES_CONFIG_DIR`/`RUSTYFILES_INSTANCE`/
  `RUSTYFILES_MULTI_INSTANCE` set showed the standard modern Windows `#32770`
  dialog in rustypad or still reached the normal RustyFiles session. Owner
  disabled while modal, Escape closed, owner re-enabled, app stayed alive;
  Save As `copy.txt` wrote `xhello` and retitled to `copy.txt - rustypad`;
  overwrite prompt on `note.txt` needed a second Enter; Russian title `Открыть`
  and filter `Текстовые файлы (...)` confirmed in screenshots. Not yet tested
  live: RustyFiles not running (`--pick` process), selecting an existing file
  through the picker (automated click did not select; manual), real isolated
  stand, full lifecycle.
- Open upstream PRs #7013 "Open and Save windows go along…" (and #6991/#7010)
  are **not merged**; they concern steering the standard Windows dialog's
  folder, not replacing it, and are not an add-on API.
- An earlier note that "IFileDialog was blocked on the dev Windows 11 build /
  before creating a window" was a test-harness artifact (the picker opens in a
  separate RustyFiles process); the live checks above confirmed the dialogs
  open and work. This integration remains **not a documented add-on API**.

## Relevant upstream changes since the pinned baseline

| Area | Verified change | Impact on rustypad | Action |
| --- | --- | --- | --- |
| `docs/addons.md` | `52ab3c6c` (2026-12-27) adds optional `locales`; unchanged at `b7be8850`. Rules 1–7 and entry requirements unchanged; VirusTotal requirement confirmed (lines 36–38); update = newer `version` + new files (~line 155); PR title style example (~line 166) "MyAddon in the add-on list is 0.2.0" | No change required for 0.1.0; next version must update entry values and PR must include a new VirusTotal link | Follow `docs/addons.md` for the next catalog update |
| `addons.json` | At `fc08c41`: 21 entries, last `obriva`. At `f93bce69`/`c34d2e7c`: 23 entries, last `rusty-rdc`. At `b7be8850`: **25 entries**, `rustypad` 24th (index 23, listed as experimental, version 0.1.0), last `dockplay` | For the next version replace the existing `rustypad` entry (version, URL, SHA-256, size) — do not append a duplicate | Listing accepted via PR #7018 (merged 2026-12-27T21:05:44Z); maintainer reformatted entry in `471d0a4c` only |
| `addons.rs` / `addons_page.rs` (since `11c2033`) | Optional `locales`; `remove_start_entries()` cleanup when RustyFiles itself is uninstalled; off-UI-thread install/extension/browser-check caching; card state and locale display changes; at `b7be8850` only a 3-line hypersnip settings-search fix in `addons_page.rs`. Contract unchanged: launch `<exe> --theme <...> --lang <...>` + `RUSTYFILES_LOOK=<addons folder>\look.json` (Open passes no file path); Remove runs catalog `uninstall` only if it starts with `--`, polls `running_in` ~3 s then `end_in` → `TerminateProcess`; generic add-on Update still does **not** stop a running process (`install_blocking` only special-cases hyperdrive/hyperdownload/hypersnip); `look.json` v1 schema/behaviour unchanged; no dialog env var/API | Compatible with rustypad 0.1.0; `remove_start_entries()` is RustyFiles' own-uninstall cleanup, not rustypad's | None for 0.1.0 |
| `crates/rf-dialog`, `crates/rf-win/src/dialog_reg.rs`, `crates/rf-app/src/picker.rs` (observed 2026-12-27/28; unchanged at 21:48–21:51 UTC check) | Per-user HKCU COM hook for `FileOpenDialog`/`FileSaveDialog` (`IFileOpenDialog`/`IFileSaveDialog`) → named pipe → `rustyfiles.exe --pick <pipe>` picker window; setting "rustyfiles in Open / Save dialogs" (default on for fresh installs); bypasses list, `RUSTYFILES_WINDOWS_DIALOG=1`, 32-bit/elevated apps | **Not an add-on API**, but intercepts any app using COM `IFileOpenDialog`/`IFileSaveDialog`; rustypad 0.1.0 used legacy `comdlg32` so the standard Windows dialog appeared | rustypad's uncommitted 0.2.0 working tree uses COM `IFileOpenDialog`/`IFileSaveDialog` and clears inherited `RUSTYFILES_CONFIG_DIR`/`RUSTYFILES_INSTANCE`/`RUSTYFILES_MULTI_INSTANCE` once at startup; live checks passed hook ON/OFF, EN/RU labels, Save As/overwrite, isolated-env routing, modality/Escape (2026-12-28); remaining live cases: RustyFiles not running, file selection in picker, isolated stand, lifecycle |
| Catalog test constraints (audited at `fc08c41`) | `every_listed_add_on_names_a_logo…` requires an `https://` icon; `who_made_an_addon` requires `by: community` + `author`; search test asserts "hyper" returns exactly hyperdownload/hyperdrive/hypertask/hypersnip (rustypad is safe); `every_listed_add_on_locale…` applies only when `locales` is present (absent for rustypad) | Final entry satisfied all of them | Catalog tests with the final entry at `f93bce69` and `c34d2e7c`: 13 passed each (+ `who_made_an_addon` 1 each); earlier 13/13 at `fc08c41`; rerun after the next update |
| `crates/rf-glass/src/engine.rs` (since `11c2033`) | Changed +63/-7 (commits `b9a34a3d`, `4f77a19a`, `ff20b630`: Windows 10/Dock glass internals) | No public API change; not in rustypad's pinned `rf-glass` rev (`d8a815d`) | Do **not** bump the pin blindly; keep `d8a815d` until a separate dependency task with material tests |
| Workspace `Cargo.toml` | GPUI pins stay `gelenmedya/rf-gpui` rev `99997d0a547bdcf5295c26cd5b29f4f0e21166e0` (unchanged at `b7be8850`) | Upstream uses its own `rf-gpui` fork; rustypad stays on crates.io GPUI 0.3.0 + `gpui-component` 1.1.0 + local renderer patch | Keep the local renderer patch; revisit on any GPUI update |

No mandatory adaptation for rustypad 0.1.0; no dependency update; rustypad 0.1.0
is accepted and listed as experimental. Upstream `main` moves fast (two add-on
merges within ~30 minutes were observed during the check); re-fetch before the
next catalog update and replace the existing entry.

## Pins used by rustypad (verified in Cargo.toml / Cargo.lock, 2026-12-27)

- Rust toolchain: `1.100.0` (`rust-toolchain.toml`), edition 2024,
  target `x86_64-pc-windows-msvc`.
- `gpui = "=0.3.0"` and `gpui_platform = "=0.3.0"` from crates.io.
- `gpui-component = "=1.1.0"` from crates.io (only its `Textarea`/
  `TextareaState` editing engine and edit actions).
- `rf-glass`: git dependency on
  `https://github.com/gelenmedya/rustyfiles` rev
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8` (Cargo.lock version reports
  `1.3.5-beta.2`). Never float to `main`.
- `windows = "0.62"` (`windows 0.62.2` in lock), `raw-window-handle = "0.6"`.
- Vendored `vendor/gpui_renderer_d3d11` 0.3.0 (Apache-2.0) with the single-line
  change `CreateTargetForHwnd(hwnd, true)` in
  `vendor/gpui_renderer_d3d11/src/directx_renderer.rs` so `rf-glass` can
  compose behind GPUI (same change carried by RustyFiles' `rf-gpui` fork). See
  `vendor/gpui_renderer_d3d11/README.md` and `THIRD_PARTY_NOTICES.md`. Keep
  until upstream GPUI renders content as topmost target; do not extend without
  documented reason and license check.
- `cargo-audit` pinned to **0.23.0** (CI workflows, `scripts/common.ps1`,
  `setup.ps1`, `check.ps1`).
- `cargo audit` (2026-12-27): exit 0, no known vulnerabilities; two allowed
  unmaintained transitive crate warnings with no fixed upgrades:
  `paste 1.0.15` (RUSTSEC-2024-0436) and `ttf-parser 0.25.1`
  (RUSTSEC-2026-0192). Do not auto-upgrade the dependency tree; review updates
  individually with tests.

## Known compatibility notes and limitations

- Upstream `main` is not assumed compatible with the installed/tested
  RustyFiles version or with rustypad's pin; distinguish latest `main`, latest
  stable release (`v1.3.4`), installed copy, tested copy and pinned dependency.
- RustyFiles has no generic add-on API to open the currently selected file;
  Settings → File types stores a versioned absolute path (documented in
  `docs/INTEGRATION.md`). The launch contract still works via CLI.
- Upstream develops GPUI via `rf-gpui`; rustypad remains on official crates.io
  GPUI 0.3.0 with the local one-line renderer patch. Future GPUI 0.3.x/0.4
  updates must be checked against both `rf-glass` and this patch.
- HyperGlass fallback decisions are unit-tested; forced GPU failure and old
  Windows runtime behaviour are not verified on this Windows 11 machine.
- Windows DPI 125/150%, physical Cyrillic/IME, full native dialog visual pass
  and each RustyFiles appearance control remain manual/owner checklist items
  (the owner's local manual checklist, ignored by Git).
- rustypad `v0.1.0` is published from the clean-history public repository by
  GitHub Actions and **listed** in upstream `addons.json` as a community add-on
  marked experimental (PR #7018 merged 2026-12-27T21:05:44Z; 24th of 25 entries
  at `b7be8850`, last `dockplay`). For the next version: update the existing
  entry (version, release URL, SHA-256, size), include a new VirusTotal scan
  link in the PR, use the `docs/addons.md` PR title style, rerun catalog tests;
  `scripts/prepare-addon-entry.ps1` currently appends and needs an
  update/replace mode. Repository has no code signing and no ARM64 package
  claim.
- Post-acceptance gaps: **implemented in the uncommitted 0.2.0 working tree
  (2026-12-28, unreleased; version still 0.1.0)** — RustyFiles Open/Save picker
  via COM `IFileOpenDialog`/`IFileSaveDialog` (0.1.0 used legacy `comdlg32`) and
  save safety (resolve symbolic links/junctions, update the link target,
  `ReplaceFileW` for existing Windows files; creation time/DACL/ADS/hidden
  verified locally; hard links broken; EFS/owner/SACL not claimed). Full
  `check.bat` passed locally on 2026-12-28 with 128 tests (77 unit + 29
  `file_io` + 16 `recovery` + 6 `startup`); 8 file-symlink tests skipped on the
  non-admin machine (error 1314); symlink coverage still needs a
  CI/symlink-capable run; release/catalog update pending.

## Sources checked

Fresh check 2026-12-27 21:48–21:51 UTC (GitHub API/raw; `main` identical to
`b7be8850e69ed6e1def58d20178dfd16e7b3a38d`, 0 commits since the 21:25–21:33 UTC
check; `docs/addons.md` unchanged since `52ab3c6c`; releases unchanged; hook
source files `crates/rf-dialog`, `crates/rf-win/src/dialog_reg.rs`,
`crates/rf-app/src/picker.rs` re-checked; RustyNotes
`nilcasane/rustynotes` main `73d54b1088accca41f5e49a50deecf7e6ac27d46` checked
for the environment-clearing behavior).

Fresh check 2026-12-27 21:25–21:33 UTC (GitHub API/raw):

- GitHub API commits `main`:
  <https://api.github.com/repos/gelenmedya/rustyfiles/commits/main> (verified
  `b7be8850e69ed6e1def58d20178dfd16e7b3a38d`, 2026-12-27T21:26:12Z; moved from
  `471d0a4c` during the check).
- Compare API:
  <https://api.github.com/repos/gelenmedya/rustyfiles/compare/fc08c41c8be38840b4b6d126bbd736be5b518769...b7be8850e69ed6e1def58d20178dfd16e7b3a38d>
  (187 commits) and
  `.../compare/4955ea3e...471d0a4c` (22 commits / 24 files; catalog `f7e915ac`,
  `c4f5c954`, `471d0a4c`; 19 non-catalog commits / 23 files).
- Releases API: <https://api.github.com/repos/gelenmedya/rustyfiles/releases>
  (`v1.3.4` latest stable; `v1.3.5-beta.2` latest prerelease).
- Raw files at `b7be8850`: `docs/addons.md`, `addons.json`, `Cargo.toml`,
  `crates/rf-app/src/addon_look.rs`, `crates/rf-app/src/addons.rs`,
  `crates/rf-app/src/addons_page.rs`, `crates/rf-glass/src/engine.rs`,
  `crates/rf-app/src/picker.rs`, `crates/rf-win/src/dialog_reg.rs`,
  `crates/rf-dialog/src/{lib,ipc,proto}.rs`.
- PR #7018 API/comments (`gelenmedya/rustyfiles#7018`), merge commit
  `c4f5c9542496a844658bcefc757f35142ab2d3de`, maintainer commit `471d0a4c`.
- Dialog research additional sources: `gpui_platform_windows` 0.3.0 COM dialog
  usage; RustyNotes `nilcasane/rustynotes` and Quick Share
  `ilryz/rfquickshare`; open upstream PRs #7013/#6991/#7010 (not merged).
- Earlier 2026-12-27 ~15:40 UTC check (historical): `fc08c41` full audit; temp
  shallow clones/tests at `f93bce69` and `c34d2e7c`; no full raw-file audit
  repeated after `fc08c41` (the 21:25–21:33 UTC check verified contract paths
  unchanged and `docs/addons.md` unchanged since `52ab3c6c`).
- Local repository: `Cargo.toml`, `Cargo.lock`, `vendor/gpui_renderer_d3d11/`,
  `THIRD_PARTY_NOTICES.md`, local cargo git checkout of `rf-glass` at
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8`.

## Update procedure

When performing a real fresh check: fetch the actual `main` commit and latest
release, compare to the commit/date above, inspect changed add-on/look/CLI/
`rf-glass`/GPUI-direction files, record verified changes/impact/risks here and
in `docs/INTEGRATION.md`/`docs/ADDON_COMPLIANCE.md` as needed, and update the
checked date only when the check actually ran. If the network is unavailable,
say so and keep the previous verified date/state.
