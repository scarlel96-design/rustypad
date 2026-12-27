# Upstream tracking — RustyFiles and dependency contracts

This is the compact record of the last **actually verified** upstream state
relevant to rustypad. It is not a full commit history. Update it only after a
real check, keep the date truthful, and record sources. Detailed integration
research lives in `docs/INTEGRATION.md`; compliance status in
`docs/ADDON_COMPLIANCE.md`.

## Last verified check

- **Checked on:** 2026-12-27 (~15:40 UTC; GitHub API/raw checks via the host
  network).
- **Repository:** <https://github.com/gelenmedya/rustyfiles> (`main`).
- **Pinned dependency / audited baseline:**
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8` (2026-12-27T01:08:44Z, "The first
  letter of a menu row's name marks it when no row has that key").
- **Earlier verified `main` checkpoints:** `9a1166957b35c23dea776cad9b525fff773bba34`
  (2026-12-27T03:05:41Z) and `11c2033d1ac856f548b64429a601d7ed9e0a987b`
  (2026-12-27T03:57:10Z).
- **Fresh audit verified `main`:** `fc08c41c8be38840b4b6d126bbd736be5b518769`
  (2026-12-27T15:08:20Z, "Merge pull request #6854 …"), **577 commits ahead**
  of `11c2033...` (compare payload capped at 250 commits / 240 files) and
  **627 commits ahead** of the pinned baseline `d8a815d...` (derived).
  Upstream `main` advanced later the same day (see "Catalog verification
  follow-up" below); no full docs/upstream re-audit was done after `fc08c41`.
- **Latest published GitHub Release:** `v1.3.4` (published 2026-12-24T18:21:28Z)
  — unchanged; latest prerelease `v1.3.5-beta.2`
  (2026-12-26T19:15:55Z); workspace version on `main` is `1.3.5-beta.2`.
- **Installed RustyFiles copy tested (isolated):**
  `1.3.5-nightly.20261225.g71619f2` (not modified by rustypad work).
- **Look contract version:** `look.json` layout `version: 1` — unchanged.
- **Official requirements:** <https://github.com/gelenmedya/rustyfiles/blob/main/docs/addons.md>
  — changed once since the last audited `c870ec2b0d48d76b25852bcb1a48fabf87e83eb4`:
  commit `52ab3c6cf3e7badd11a17d3c54483bbd83ff5f72` (2026-12-27T05:35:46Z) adds
  the optional `locales` map (localized `summary`/`description`/`usage` keyed
  by language code; missing fields fall back to English). Rules 1–7 and entry
  requirements are unchanged; the rustypad 0.1.0 entry uses English fields
  only (no `locales`; optional later).
- **Catalog at `fc08c41`:** <https://github.com/gelenmedya/rustyfiles/blob/main/addons.json>
  — schema/fields unchanged, **21 entries**, last `obriva`. New entries since
  `11c2033`: `rustysweep`, `rfglide`, `obriva`, plus several updates and
  translations of existing entries. The final rustypad patch was later generated
  against upstream `addons.json` at `f93bce69` (23 entries, last `rusty-rdc`;
  unchanged at `c34d2e7c`).

## Catalog verification follow-up (same day, 2026-12-27)

- When `scripts/prepare-addon-entry.ps1` was re-run with the final artifacts
  (fixes `0635357` + `073a5c4`), upstream `main` was
  `f93bce69c831abe3babf22aa9fc613f9701aeb69`. Upstream `addons.json` was
  23 entries, 87,291 B, SHA-256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`; new
  entries since `fc08c41` include `mrpicker` and `rusty-rdc` (last existing
  entry before `rustypad`).
- During QA, upstream `main` advanced again to
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c`; its changed files outside the
  catalog were 10 non-catalog `rf-*` files (`rf-app` archive_view/folder_view/
  image_cache/preview, `rf-linux` devices/platform, `rf-ui` input/layout & size,
  `rf-win` winkey fakes/service). `addons.json` was unchanged between
  `f93bce69` and `c34d2e7c` (same 87,291 B / SHA-256 / 23 entries / last
  `rusty-rdc`), so the generated patch applied cleanly and matched
  `dist\addons.json.new` (24 entries; 23 upstream unchanged + `rustypad` last;
  90,073 B, SHA-256
  `b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06`) byte-
  identically at both commits.
- Catalog tests with the final regenerated artifacts:
  - at `f93bce69`: `cargo test -p rf-app --lib addons_page --locked` exit 0 —
    **13 passed, 0 failed, 0 ignored** (2889 filtered; compile 10m45s);
    `who_made_an_addon` 1 passed;
  - at `c34d2e7c`: same command exit 0 — **13 passed, 0 failed, 0 ignored**
    (2892 filtered); `who_made_an_addon` 1 passed; only pre-existing upstream
    warnings; temp clones deleted.
  - Earlier at `fc08c41` with the previous wording revision: 13/13 (historical).
- This follow-up verified only `addons.json` unchanged between `f93bce69` and
  `c34d2e7c`, the patch, and the catalog tests; the full docs/upstream audit
  remains the `fc08c41` check above. Re-check upstream `main` before the PR and
  rerun `prepare-addon-entry.ps1` if `addons.json` moved.

## Relevant upstream changes since the pinned baseline

| Area | Verified change | Impact on rustypad | Action |
| --- | --- | --- | --- |
| `docs/addons.md` | `52ab3c6c` (2026-12-27) adds optional `locales`; rules 1–7 and entry requirements unchanged | No change required; English `summary`/`description`/`usage` remains valid | None for 0.1.0; optional `locales` later |
| `addons.json` | At `fc08c41`: 21 entries, last `obriva` (new `rustysweep`, `rfglide`, `obriva`, updates/translations). At `f93bce69`/`c34d2e7c`: 23 entries, last `rusty-rdc` (new since `fc08c41`: `mrpicker`, `rusty-rdc`), 87,291 B, SHA-256 `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639` | Append rustypad after `rusty-rdc`; rerun `prepare-addon-entry.ps1` if upstream advances before the PR | Final entry/patch generated against `f93bce69` and verified at `c34d2e7c`; PR not submitted yet |
| `addons.rs` / `addons_page.rs` (since `11c2033`) | Optional `locales`; `remove_start_entries()` cleanup when RustyFiles itself is uninstalled; off-UI-thread install/extension/browser-check caching; card state and locale display changes. Contract unchanged: launch `<exe> --theme <...> --lang <...>` + `RUSTYFILES_LOOK=<addons folder>\look.json` (Open passes no file path); Remove runs catalog `uninstall` only if it starts with `--`, polls `running_in` ~3 s then `end_in` → `TerminateProcess`; generic add-on Update still does **not** stop a running process (`install_blocking` only special-cases hyperdrive/hyperdownload/hypersnip); `look.json` v1 schema/behaviour unchanged | Compatible with rustypad 0.1.0; `remove_start_entries()` is RustyFiles' own-uninstall cleanup, not rustypad's | None for 0.1.0 |
| Catalog test constraints (audited at `fc08c41`) | `every_listed_add_on_names_a_logo…` requires an `https://` icon; `who_made_an_addon` requires `by: community` + `author`; search test asserts "hyper" returns exactly hyperdownload/hyperdrive/hypertask/hypersnip (rustypad is safe); `every_listed_add_on_locale…` applies only when `locales` is present (absent for rustypad) | Final entry satisfies all of them | Catalog tests with the final entry at `f93bce69` and `c34d2e7c`: 13 passed each (+ `who_made_an_addon` 1 each); earlier 13/13 at `fc08c41` (see `docs/INTEGRATION.md`) |
| `crates/rf-glass/src/engine.rs` (since `11c2033`) | Changed +63/-7 (commits `b9a34a3d`, `4f77a19a`, `ff20b630`: Windows 10/Dock glass internals) | No public API change; not in rustypad's pinned `rf-glass` rev (`d8a815d`) | Do **not** bump the pin blindly; keep `d8a815d` until a separate dependency task with material tests |
| Workspace `Cargo.toml` | GPUI pins stay `gelenmedya/rf-gpui` rev `99997d0a547bdcf5295c26cd5b29f4f0e21166e0` | Upstream uses its own `rf-gpui` fork; rustypad stays on crates.io GPUI 0.3.0 + `gpui-component` 1.1.0 + local renderer patch | Keep the local renderer patch; revisit on any GPUI update |

No mandatory adaptation for rustypad 0.1.0; no dependency update; catalog tests
with the final entry passed at `f93bce69` and `c34d2e7c` (13/13 each, plus
`who_made_an_addon` 1 each); earlier 13/13 at `fc08c41`. Upstream `main` is
still moving — re-check before the PR.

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
  GitHub Actions; the final catalog entry/patch have been generated from the
  public release (script fixes `0635357` + `073a5c4`), public HTTPS
  install/open/live look/remove was verified, and the upstream catalog tests
  passed with the final entry at `f93bce69` and `c34d2e7c` (+ earlier
  `fc08c41`). The catalog PR is **not submitted yet** (owner action); upstream
  `main` is still moving and RustyFiles maintainer acceptance is still
  required. No code signing; no ARM64 package claimed.

## Sources checked (2026-12-27 ~15:40 UTC; catalog follow-up same day)

- GitHub API commits `main`:
  <https://api.github.com/repos/gelenmedya/rustyfiles/commits/main> (fresh
  audit: `fc08c41c8be38840b4b6d126bbd736be5b518769`).
- Compare API:
  <https://api.github.com/repos/gelenmedya/rustyfiles/compare/11c2033d1ac856f548b64429a601d7ed9e0a987b...fc08c41c8be38840b4b6d126bbd736be5b518769>
  (577 commits; payload capped at 250 commits / 240 files) and
  <https://api.github.com/repos/gelenmedya/rustyfiles/compare/d8a815dac73a374ae00fd76a747cae0e1d870ca8...fc08c41c8be38840b4b6d126bbd736be5b518769>
  (627 commits ahead of the pin, derived).
- Releases API: <https://api.github.com/repos/gelenmedya/rustyfiles/releases>
  (`v1.3.4` latest stable; `v1.3.5-beta.2` latest prerelease).
- Raw files at `fc08c41`: `docs/addons.md`, `addons.json`, `Cargo.toml`,
  `crates/rf-app/src/addon_look.rs`, `crates/rf-app/src/addons.rs`,
  `crates/rf-app/src/addons_page.rs`, `crates/rf-win/src/folder_procs.rs`,
  `crates/rf-glass/src/engine.rs`; path-history API for `docs/addons.md` and
  `addons.json`.
- Catalog verification follow-up (QA, same day): temp shallow clones of upstream
  `main` at `f93bce69c831abe3babf22aa9fc613f9701aeb69` and
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c`; `addons.json` compared unchanged
  between them (87,291 B, SHA-256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`, 23
  entries, last `rusty-rdc`); `git apply --check`/`git apply` + catalog tests
  run at both; no full raw-file audit repeated after `fc08c41`.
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
