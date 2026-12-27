---
name: rustyfiles-upstream
description: Verify RustyFiles add-on rules, look.json, CLI and catalog compatibility against verified upstream sources before integration, UI, packaging or release changes.
---

# RustyFiles upstream and add-on contract

Use before integration, look/theme/material, CLI, packaging, catalog or release
work. The detailed researched state lives in `docs/INTEGRATION.md`,
`docs/UPSTREAM_TRACKING.md` and `docs/ADDON_COMPLIANCE.md`.

## Verified baseline (fresh audit checked 2026-12-27 ~15:40 UTC; catalog follow-up same day)

- Repository: <https://github.com/gelenmedya/rustyfiles> (`main`).
- Pinned dependency / audited baseline: `d8a815dac73a374ae00fd76a747cae0e1d870ca8`.
- Earlier verified `main` checkpoints: `9a1166957b35c23dea776cad9b525fff773bba34`
  and `11c2033d1ac856f548b64429a601d7ed9e0a987b` (2026-12-27T03:57:10Z).
- Fresh audit `main`: `fc08c41c8be38840b4b6d126bbd736be5b518769`
  (2026-12-27T15:08:20Z). It is **577 commits ahead** of `11c2033...` (compare
  payload capped at 250 commits / 240 files) and **627 commits ahead** of the
  pinned baseline (derived).
- Catalog verification follow-up (same day): upstream `main` advanced to
  `f93bce69c831abe3babf22aa9fc613f9701aeb69`, then
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c`. `addons.json` was unchanged
  between them (87,291 B, SHA-256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`,
  **23 entries**, last `rusty-rdc`; new since `fc08c41`: `mrpicker`,
  `rusty-rdc`); the other 10 changed files at `c34d2e7c` were non-catalog
  `rf-app`/`rf-linux`/`rf-ui`/`rf-win` files not audited in detail. No full
  docs/upstream re-audit was repeated after `fc08c41` — re-check `main` before
  the PR.
- Relevant differences at `fc08c41`: `docs/addons.md` changed once since audited
  `c870ec2b...` — commit `52ab3c6cf3e7badd11a17d3c54483bbd83ff5f72`
  (2026-12-27T05:35:46Z) adds the optional `locales` map (localized
  `summary`/`description`/`usage`, missing fields fall back to English); rules
  1–7 and entry requirements unchanged. `addons.json` at `fc08c41` had **21
  entries**, last `obriva`; new since `11c2033`: `rustysweep`, `rfglide`,
  `obriva` (plus updates/translations); later at `f93bce69`/`c34d2e7c` 23
  entries, last `rusty-rdc`. `addons.rs`/`addons_page.rs` added optional
  `locales`, `remove_start_entries()` cleanup when RustyFiles itself is
  uninstalled, off-UI-thread install/extension/browser-check caching, card state
  and locale display. No new public release (latest stable `v1.3.4`, 2026-12-24;
  latest prerelease `v1.3.5-beta.2`, 2026-12-26; workspace version on main
  `1.3.5-beta.2`; installed isolated test copy reported
  `1.3.5-nightly.20261225.g71619f2`). `crates/rf-glass/src/engine.rs` changed
  +63/-7 since `11c2033` (commits `b9a34a3d`, `4f77a19a`, `ff20b630`: Windows
  10/Dock glass internals; earlier `02f75c00` Windows 10 capture re-exclusion fix);
  no public API change and not in rustypad's pinned `rf-glass` rev — keep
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
  historical). No mandatory adaptation for rustypad 0.1.0.
- Upstream `Cargo.toml` pins GPUI crates from `rf-gpui` rev
  `99997d0a547bdcf5295c26cd5b29f4f0e21166e0` (unchanged); rustypad uses crates.io
  GPUI 0.3.0 + gpui-component 1.1.0 + one-line vendor renderer patch.
- Always compare fresh upstream state before relying on these facts.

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
