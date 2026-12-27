# Upstream tracking — RustyFiles and dependency contracts

This is the compact record of the last **actually verified** upstream state
relevant to rustypad. It is not a full commit history. Update it only after a
real check, keep the date truthful, and record sources. Detailed integration
research lives in `docs/INTEGRATION.md`; compliance status in
`docs/ADDON_COMPLIANCE.md`.

## Last verified check

- **Checked on:** 2026-12-27 (~07:25 UTC; GitHub API/raw checks via the host
  network).
- **Repository:** <https://github.com/gelenmedya/rustyfiles> (`main`).
- **Previous audited/pinned baseline:** `d8a815dac73a374ae00fd76a747cae0e1d870ca8`
  (2026-12-27T01:08:44Z, "The first letter of a menu row's name marks it when
  no row has that key").
- **Previously verified `main`:** `9a1166957b35c23dea776cad9b525fff773bba34`
  (2026-12-27T03:05:41Z).
- **Current verified `main`:** `11c2033d1ac856f548b64429a601d7ed9e0a987b`
  (2026-12-27T03:57:10Z, "A program that never answers a click on its
  notification does not hold up the Dock"), **21 commits ahead** of
  `9a116695...` and **50 commits ahead** of the pinned baseline.
- **Latest published GitHub Release:** `v1.3.4` (published 2026-12-24T18:21:28Z)
  — unchanged; latest prerelease `v1.3.5-beta.2`
  (2026-12-26T19:15:55Z); workspace version on `main` is `1.3.5-beta.2`.
- **Installed RustyFiles copy tested earlier (isolated):**
  `1.3.5-nightly.20261225.g71619f2` (not modified by rustypad work).
- **Look contract version:** `look.json` layout `version: 1` — unchanged.
- **Official requirements:** <https://github.com/gelenmedya/rustyfiles/blob/main/docs/addons.md>
  — unchanged (last commit touching it `c870ec2b0d48d76b25852bcb1a48fabf87e83eb4`,
  2026-12-24).
- **Catalog:** <https://github.com/gelenmedya/rustyfiles/blob/main/addons.json>
  — schema/fields unchanged, 18 entries; latest change was the Brimsy append
  (`35beb47058` / `f2a7063c4d`), already present at `9a116695`; no change in
  the `9a116695` → `11c2033` range.

## Relevant upstream changes since the pinned baseline

| Area | Verified change | Impact on rustypad | Action |
| --- | --- | --- | --- |
| `docs/addons.md` | Unchanged | No new add-on rule | None |
| `addons.json` | Unchanged in the last range (18 entries; Brimsy append noted earlier) | None to rustypad contract; catalog shape unchanged | None |
| `9a116695` → `11c2033` | 21 commits / 34 files: Dock/desktop, toast activation (`crates/rf-win/src/toasts/activate.rs`), compact menus, heatmap date option, DirectLook Windows 10 opaque-ground fix, cloud-sync fallback | No add-on contract, look writer, launcher or install/update/remove contract change | None |
| Add-on look/store/launcher at `11c2033` | `crates/rf-app/src/addon_look.rs`, `addons.rs`, `addons_page.rs` unchanged in contract: launch args (`--theme`, `--lang`, `RUSTYFILES_LOOK`; Open passes no file path) | Compatible with rustypad CLI | None |
| Add-on Remove/Update lifecycle at `11c2033` | Remove: `crates/rf-app/src/addons_page.rs:786-858` waits up to ~3 s polling `running_in` for processes from the add-on folder (no close request/`WM_CLOSE`), then `crates/rf-win/src/folder_procs.rs:43-61` `end_in` calls `TerminateProcess(handle, 1)`, then `addons::remove` deletes the add-on folder only; `uninstall` is run only if the field starts with `--`. Update: `addons.rs:926-998` + `addons_page.rs:572-618` does **not** stop/kill a running old rustypad for generic add-ons; it installs the new version beside the old one and removes the old folder on a best-effort basis (a running old process can keep its folder locked). Settings/recovery stay outside the add-on folder. | Confirms rustypad's recovery design is necessary (forced `TerminateProcess` on Remove) and that user data must live outside the add-on folder; Update while an old instance runs may leave the old folder until that window closes | None for 0.1.0; documented in `docs/INTEGRATION.md` |
| `crates/rf-glass/src/engine.rs` | Only post-pin `rf-glass` change: commit `02f75c0090` (+38 lines) Windows 10 Desktop Duplication capture exclusion on re-show | Not in rustypad's pinned `rf-glass` rev; affects Windows 10 capture, not the look contract or Windows 11 target | Do **not** bump the pin blindly; evaluate in a separate dependency task with material tests |
| Workspace `Cargo.toml` | GPUI pins stay `gelenmedya/rf-gpui` rev `99997d0a547bdcf5295c26cd5b29f4f0e21166e0` | Upstream uses its own `rf-gpui` fork; rustypad stays on crates.io GPUI 0.3.0 + `gpui-component` 1.1.0 + local renderer patch | Keep the local renderer patch; revisit on any GPUI update |

No mandatory adaptation for rustypad 0.1.0; no dependency update.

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
- Upstream now develops GPUI via `rf-gpui`; rustypad remains on official
  crates.io GPUI 0.3.0 with the local one-line renderer patch. Future GPUI
  0.3.x/0.4 updates must be checked against both `rf-glass` and this patch.
- HyperGlass fallback decisions are unit-tested; forced GPU failure and old
  Windows runtime behaviour are not verified on this Windows 11 machine.
- Windows DPI 125/150%, physical Cyrillic/IME, full native dialog visual pass
  and each RustyFiles appearance control remain manual/owner checklist items
  (the owner's local manual checklist, ignored by Git).
- Public GitHub repository/CI/tag release, public-release-based catalog entry
  generation, public HTTPS install verification and PR submission are not done
  (owner/public actions; see `docs/PROJECT_STATUS.md`). No code signing; no
  ARM64 package claimed.

## Sources checked (2026-12-27 ~07:25 UTC)

- GitHub API commits `main`:
  <https://api.github.com/repos/gelenmedya/rustyfiles/commits/main> (commit
  `11c2033d1ac856f548b64429a601d7ed9e0a987b`).
- Compare API:
  <https://api.github.com/repos/gelenmedya/rustyfiles/compare/d8a815dac73a374ae00fd76a747cae0e1d870ca8...11c2033d1ac856f548b64429a601d7ed9e0a987b>
  (50 commits) and
  <https://api.github.com/repos/gelenmedya/rustyfiles/compare/9a1166957b35c23dea776cad9b525fff773bba34...11c2033d1ac856f548b64429a601d7ed9e0a987b>
  (21 commits, 34 files).
- Releases API: <https://api.github.com/repos/gelenmedya/rustyfiles/releases>
  (`v1.3.4` latest stable; `v1.3.5-beta.2` latest prerelease).
- Raw files at `11c2033`: `docs/addons.md`, `addons.json`, `Cargo.toml`,
  `crates/rf-app/src/addon_look.rs`, `crates/rf-app/src/addons.rs`,
  `crates/rf-app/src/addons_page.rs`, `crates/rf-win/src/folder_procs.rs`;
  path-history API for `docs/addons.md` and `addons.json`.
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
