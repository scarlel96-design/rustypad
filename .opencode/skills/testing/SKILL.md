---
name: testing
description: Verification commands, quality gates, isolated RustyFiles stand, regression rules and honest evidence categories for rustypad.
---

# Testing and quality gates

Use for QA, verification, baseline audits, regression tests and reporting.
Never claim a check passed unless it was actually run and observed.

## Automated commands (repository root)

```powershell
cargo fmt --all -- --check
cargo check --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --locked
cargo build --release --locked
cargo audit
```

Owner double-click scripts (safe to rerun):

- `setup.bat` — verifies/installs pinned Rust + dependencies and pins
  `cargo-audit` **0.23.0** (`cargo install cargo-audit --locked --version
  0.23.0 --force` when the detected version differs/missing).
- `check.bat` — runs the full suite + debug/release builds + `cargo audit`
  0.23.0; fails with a "run setup.bat" hint if the pinned audit binary is
  absent/wrong.
- `package.bat` — builds `dist\rustypad-<version>-x64.zip` (current repository
  version 0.1.1: `rustypad-0.1.1-x64.zip`), `.sha256`, `rustypad-256.png`,
  `package-manifest.json` marked `local-build`; local-only.
- `addon-check.bat` — local readiness report (Stage A PASS; the Stage B/C
  section looks for `dist\release-metadata.json`, `dist\addons-entry.json`,
  `dist\addons.patch` and compares metadata hash/size with the local
  `dist\rustypad-<version>-x64.zip`; the local-build ZIP differs). On
  2026-12-28 Stage A passes and Stages B/C are `[----]` because no real 0.1.1
  release metadata/entry exists; the stale `dist\addons-entry.json` is 0.1.0.
  For a local B/C PASS copy the public release's metadata + CI ZIP/`.sha256`
  into gitignored `dist\` after release — optional, not catalog provenance.
- `test-addon.bat` — isolated RustyFiles stand (local manifest or
  `-PublicEntry`); `-SkipPackage -PrepareOnly` prepares without launching.
- `test-addon-lifecycle.bat` — owner-guided semi-automated Remove/Update
  lifecycle verifier strictly under `dist\test-addon`; writes
  `dist\test-addon\lifecycle-report.json` (`origin: local-simulation`). It
  derives the current version from `Cargo.toml` and simulates the next patch
  version with the same bytes (currently 0.1.1 → 0.1.2; previously 0.1.0 →
  0.1.1). When the update phase offers the kept standalone snapshot, press
  **Not Now / Escape** (Restore/Discard consume it and the preservation check
  fails with an explanation). Full flow needs owner clicks; not run end to
  end. The 2026-12-28 automated stand covered equivalent 0.1.0 →
  local-0.1.1 steps with custom tooling.
- `test-recovery-e2e.bat` — automated real-process recovery check against
  `target\release\rustypad.exe` using Win32 `PostMessageW` window messages in
  an isolated `%TEMP%\rustypad-recovery-e2e-<guid>` config (builds release if
  the default exe is missing; `-Exe`, `-TypingMilliseconds`). Requires an
  interactive Windows desktop; **not** part of `check.bat` or CI; not a
  substitute for manual GUI review; exit 0 with final `E2E_RECOVERY_OK` only if
  all checks pass.

Set `RUSTYPAD_NO_PAUSE=1` for non-interactive runs where supported (it only
skips final "press Enter" pauses, not owner clicks in RustyFiles).

## Test layout and current baseline (2026-12-28)

- `src/*.rs` unit tests cover cli, file_io helpers (including `ReplaceFileW`
  error-code mapping 2/5/32/33/1175/1176/1177, `keeps_temporary_file`,
  `display_path` verbatim-prefix stripping, `logical_target`/`is_retargeted`),
  document cursor, look parse/colors/watcher, theme priority/palettes/alpha/
  glass washes, materials fallback table, settings parsing/paths/legacy, i18n
  completeness/fallback/errors + `unsaved_message` recovery warning +
  retargeted/`Replace*`/`save_as_retargeted_message`/`FileDialogError*`/
  `ReadFileError::SymlinkLoop` strings, `file_dialog` helpers (UTF-16/filter
  buffers, owner handle, `\\?\` verbatim-prefix stripping),
  recovery roundtrip/corruption/identity checks/handoff/stale-temp cleanup/
  liveness.
- Integration tests: `tests/file_io.rs` (35 test functions, 24 executed
  locally), `tests/recovery.rs` (16: real
  child PIDs/process liveness, multi-instance offers, byte-identical isolation
  for discard/handoff, forced kill right after Restore, blocked/missing source
  cleanup, rejected empty/collision, handoff-write failure retry, Windows
  sharing-violation failure counts, corrupt/truncated/future/mismatched/
  non-canonical preservation, stale-temp matrix, isolated add-on Remove/Update
  filesystem simulation, sequential handoffs), `tests/startup.rs` (6).
- Current total (2026-12-28, 0.1.1 release candidate; version 0.1.1, base
  commit `50229b4` plus local 0.1.1 review/release commits): `cargo test`
  reports **138 passed**; **127 tests actually executed** = 81 unit + 24
  `file_io` + 16 `recovery` + 6 `startup`. `file_io` tests cover junction
  folder following **and junction retarget**, hard-link alias old content, the
  single Windows `ReplaceFileW` preservation test
  `windows_replace_preserves_hidden_ads_acl_and_creation_time` (asserts hidden
  and system attributes plus DACL/ADS/creation time; uses `icacls` +
  `GetNamedSecurityInfoW`/
  `ConvertSecurityDescriptorToStringSecurityDescriptorW`; no separate attribute
  test), symlink absolute/relative/chain save, cross-folder symlink
  save (link in one folder, target in another: target updated, no temp debris
  beside the link, plus Save As over it), Save As over a symlink, retargeted
  links (existing, missing, directory, identical metadata), deleted symlink,
  read-only target via symlink, dangling-link policy, symlink loop (read and
  save). **Honesty caveat:** **11 file-symlink test bodies skipped locally**
  because the non-admin machine has Developer Mode off (Windows error 1314;
  explicit `SKIP`; helper panics/fails instead of skipping when
  `CI`/`GITHUB_ACTIONS` is set): dangling symlink, deleted symlink, symlink
  loop, retarget to directory, read-only target, retarget to missing, retarget
  existing, cross-folder symlink, relative symlink, Save As over symlink,
  symlink save. The 11 are not counted as verified. Junction retarget,
  hard-link and the single `ReplaceFileW` metadata test ran and passed locally.
  Re-run and report the skip honestly; the 11 symlink bodies need CI or a
  symlink-capable (Developer Mode/elevated) run — not yet observed in CI.
- 0.1.1 candidate gate (2026-12-28): full `check.bat` (`RUSTYPAD_NO_PAUSE=1`)
  passed — fmt `--check`, check, clippy `-D warnings`, `cargo test` reports 138
  passed (127 executed + 11 file-symlink skips), debug + release builds,
  `cargo audit` 0.23.0 exit 0 (two allowed unmaintained-crate warnings).
  `test-recovery-e2e.bat` 8/8 (`E2E_RECOVERY_OK`). `package.bat` local build:
  `dist\rustypad-0.1.1-x64.zip`, 6,550,352 bytes, SHA-256
  `fa8bc3601cbf98a7a1c5030e499370cdc68121d6a7f37f1fa58c7707a835ab78`
  (`origin: local-build`; never catalog values). `addon-check.bat`: Stage A
  PASS, Stages B/C `[----]`. Independent review: round 1 on base `50229b4`
  **APPROVE WITH FIXES** (no BLOCKER/HIGH; MEDIUM retarget-to-missing-target
  bug, MEDIUM stale 0.1.0/0.2.0 version/docs, LOW/NIT items); round 2 on the
  full candidate **APPROVE WITH FIXES** (no BLOCKER/HIGH; documentation/wording
  findings plus optional LOW fingerprint hardening); all findings addressed and
  final delta re-review confirmed before the local commit; residual risk: the
  11 symlink bodies could not execute locally.
  `save_as_retargeted_message` EN/RU strings and pure `is_retargeted`/retarget
  logic are unit/integration tested; the app branch
  (`is_open_document_path`/`handle_save_error`) is code-inspected only, the
  actual race was not injected live, and the Save As retarget race itself is
  not automated. Pre-release hardening gate (2026-12-27, historical) passed at
  115 tests (0.1.0).
- `cargo audit` (pinned `cargo-audit` 0.23.0): exit 0, no known
  vulnerabilities, two allowed warnings for unmaintained transitive crates
  `paste 1.0.15` (RUSTSEC-2024-0436) and `ttf-parser 0.25.1`
  (RUSTSEC-2026-0192); no fixed versions currently (re-confirmed in the
  2026-12-28 `check.bat` run). All scripts check the
  direct binary `cargo-audit.exe --version` (`cargo-audit 0.23.0`); `cargo audit
  --version` prints `cargo-audit-audit 0.23.0`.
- No headless GPUI UI test harness. UI behaviors are verified by real captures/
  manual checks (the owner's local, Git-ignored `docs/MANUAL_TESTING.md`) or the
  real-process window-message script (`test-recovery-e2e.bat`); do not invent
  GUI results.
- Real-process E2E local result: `test-recovery-e2e.bat` passed 8/8 twice on
  2026-12-27 (`E2E_RECOVERY_OK`, temp/process cleanup verified; negative `-Exe`
  path fails cleanly).

## Public release verification and catalog acceptance (2026-12-27; synced 2026-12-28)

- Clean-history public repo `thebefast6239/rustypad`: `main` = 3 commits, tag
  `v0.1.0` = `31ceda6`; fresh clone/API audit: only refs `main` + `v0.1.0`, 132
  paths, no owner guides/private/tooling files in history. CI run `52125419364`
  success; Release run `52125424062` (tag `v0.1.0`) `build` + `publish` jobs
  both success; release `v0.1.0` published 2026-12-27T15:06:22Z by
  `github-actions[bot]` with 4 assets (ZIP 6,528,740 bytes, SHA-256
  `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`,
  `.sha256`, `rustypad-256.png`, `release-metadata.json`). Old pre-clean runs
  are historical only, not provenance; post-tag local commits (`0635357`,
  `073a5c4`, `2f50c1d`, `d674dd6`, `50229b4` and the local 0.1.1
  review/release commits) are on local `main` (at the 0.1.0 release 3 ahead of
  `origin`; now ahead of `origin/main` by the post-0.1.0 local commits, not
  pushed) and not in the 0.1.0 archive.
- **Catalog accepted:** PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) merged by
  `gelenmedya` 2026-12-27T21:05:44Z (merge commit `c4f5c954`; head `f7e915ac`;
  only `addons.json`, +27/-0). Maintainer commit `471d0a4c` reformatted only
  whitespace/apostrophes (parsed JSON identical). Verified fresh upstream:
  `main` `b7be8850e69ed6e1def58d20178dfd16e7b3a38d` (2026-12-27T21:26:12Z),
  `addons.json` 25 entries, `rustypad` 24th (0-based 23, version 0.1.0,
  community, experimental, sha256 `d1d6…880bd`, size 6528740, no `uninstall`,
  no `locales`), last `dockplay`. `docs/addons.md` unchanged since `52ab3c6c`;
  VirusTotal requirement confirmed (link supplied; maintainer confirmed scan
  no detections, source at `v0.1.0` clean, SHA-256 matches release). Installed
  main RustyFiles later observed as `1.3.5-nightly.20261227.ga6a400d`.
- `scripts\prepare-addon-entry.ps1` (fixes `0635357` CRLF/ZIP+MZ and `073a5c4`
  single backslashes in `description`/`usage`) plain invocation exit 0; final
  artifacts in gitignored `dist\`: `addons-entry.json` 2,699 B (sha256
  `f13bddbcd1a7f473571539ddb33a8fff1da22211994b07f89765ae621a183e1f`; parsed
  paths single-backslash `%APPDATA%\rustypad`,
  `%LOCALAPPDATA%\rustypad`, `%APPDATA%\rustypad\settings.json`; raw JSON normal
  `\\` escapes), `addons.patch` 3,165 B (sha256
  `ac9c4f8ae346d64496a8d245d79a4e0f60683547397e89df5bee605d5c9ac235`; 38 lines,
  hunk `@@ -789,6 +789,33 @@`, 27 added data lines, 0 removed) and
  `addons.json.new` 90,073 B (sha256
  `b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06`; 24
  entries). Upstream `addons.json` at `f93bce69` and unchanged at `c34d2e7c`
  (23 entries, 87,291 B, sha256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`, last
  `rusty-rdc`; new since `fc08c41`: `mrpicker`, `rusty-rdc`); patch appends
  after `rusty-rdc`; `git apply --check`/`git apply` exit 0 at both and result
  byte-identical to `addons.json.new`, old 23 entries unchanged. Templates are
  historical placeholders only.
- Public HTTPS GUI check in isolated copy of installed RustyFiles
  `1.3.5-nightly.20261225.g71619f2` (owner's main RustyFiles untouched;
  `test-addon.ps1 -SkipPackage -PublicEntry dist\addons-entry.json`): install
  from add-on card with SHA-256 check + logo, exactly 4 installed files,
  `installed.json` 0.1.0; Open (`--theme system --lang system`,
  `RUSTYFILES_LOOK`); live look dark/mica → light/solid → dark/mica (~1 s,
  unsaved text preserved); Remove with unsaved text (window gone ~5 s, recovery
  snapshot preserved; two runtime-locked files remained on disk after remove
  because the process was exiting — upstream nuance, not data-safety); standalone
  Restore restored exact text via handoff. **Update stayed PARTIAL:** no second
  public release update tested (only earlier local same-bytes 0.1.0→0.1.1
  simulation).
- Upstream catalog tests with FINAL regenerated entry in temp shallow clones at
  `f93bce69c831abe3babf22aa9fc613f9701aeb69` and
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c`: `cargo test -p rf-app --lib
  addons_page --locked` → **13 passed, 0 failed, 0 ignored** at both (2889
  filtered at `f93bce69`, compile 10m45s; 2892 at `c34d2e7c`); `who_made_an_addon
  --locked` → 1 passed at both; only pre-existing upstream warnings. Earlier at
  `fc08c41` with previous wording: 13 passed (2879 filtered; historical).
  Generic catalog/list/search/logo/locale checks only (they do not assert
  rustypad-specific URL/SHA-256/size).
- Fresh upstream audit 2026-12-27 ~15:40 UTC: `main` = `fc08c41` (577 ahead of
  `11c2033`, 627 ahead of pin `d8a815d`); optional `locales` in
  `docs/addons.md`; `addons.json` at `fc08c41` 21 entries, last `obriva`; no
  mandatory adaptation. Catalog follow-up same day: `f93bce69`/`c34d2e7c`
  (10 changed non-catalog `rf-*` files; `addons.json` unchanged between them:
  23 entries, last `rusty-rdc`). Fresh check 21:25–21:33 UTC: `main`
  `b7be8850e69ed6e1def58d20178dfd16e7b3a38d`, 25 entries (`rustypad` 24th, last
  `dockplay`), `docs/addons.md` unchanged since `52ab3c6c`, contract paths
  unchanged (`addons_page.rs` only a 3-line hypersnip search fix), no dialog
  env var/API; printed catalog tests with the 0.1.0 entry were verified before
  the merge (13/13 at `f93bce69`/`c34d2e7c`). Rerun tests with the updated
  entry for the next version.
- QA controls at `31ceda6` + `0635357`: fmt/check/clippy/test (115 passed)/
  `git diff --check` exit 0; PS 5.1 + pwsh 7.7.1 AST parse OK. At `073a5c4`:
  fmt/clippy/test (115 passed) exit 0; script AST parse OK (18,472 B, UTF-8 BOM,
  311 CRLF); `git diff --check` clean. Reviewer verdict for `0635357`: APPROVE
  (no BLOCKER/HIGH/MEDIUM; LOW docs sync fixed in this docs change; NIT
  optional, no code change). Reviewer delta review for `073a5c4`: APPROVE
  (flagged only stale docs facts, fixed in this docs update).

## Isolated RustyFiles stand

- `test-addon.bat` / `scripts/test-addon.ps1` copies installed RustyFiles to
  `dist\test-addon\rustyfiles-copy`, creates isolated `rustyfiles-config` and
  `rustypad-config`, writes local manifest pointing to local ZIP with computed
  SHA-256/size, and launches with `RUSTYFILES_CONFIG_DIR`,
  `RUSTYFILES_ADDONS_MANIFEST`, `RUSTYFILES_MULTI_INSTANCE=1`,
  `RUSTYPAD_CONFIG_DIR`.
- `test-addon-lifecycle.bat` builds on the same stand for Install → Open →
  Remove with unsaved text → optional standalone Restore → local Update
  simulation; it stops only processes under `dist\test-addon` and never touches
  the main RustyFiles/rustypad configs.
- Never modify the main RustyFiles installation/settings or use real user
  documents for destructive/forced-termination tests. Use temp dirs; tests use
  `RUSTYPAD_CONFIG_DIR` for isolation.
- Local manifest/lifecycle simulations do not replace public HTTPS release
  verification. The public HTTPS run against `v0.1.0` is recorded above; the
  full interactive `test-addon-lifecycle.bat` flow and a real version-to-version
  update through a second public release remain owner-manual/untested.
- `addon-check.bat` report: Stage A PASS; Stage B/C PASS locally only if the
  gitignored `dist\` holds the public release's `release-metadata.json`, the
  CI-built ZIP/`.sha256` (matching metadata), and generated
  `addons-entry.json`/`addons.patch` (otherwise those lines show yellow
  "missing"). Catalog listing itself is accepted; script report checks are
  local only.

## Quality gates (proportional)

- Gate 0 Baseline: Git status/HEAD, protect existing changes, scope and
  acceptance criteria.
- Gate 1 Upstream: fresh relevant RustyFiles check for integration/UI/
  materials/CLI/dependencies/packaging/release; `/addon`, `/sync-upstream`,
  `/release` always fresh.
- Gate 2 API: exact version/signature/features/platform/source verified before
  using new APIs; no invented methods.
- Gate 3 Implementation: real behavior, no fake buttons/stubs, errors handled,
  scope respected, working functionality preserved.
- Gate 4 Automated Verification: commands above proportionate to risk; full
  set for substantial or release-stage changes.
- Gate 5 Independent Review: actual diff reviewed by `reviewer` for substantive,
  integration, UI or data-safety changes; BLOCKER/HIGH fixed. Pre-release
  hardening review finished with no BLOCKER/HIGH (1 MEDIUM + 4 LOW fixed/
  addressed, 2 SUGGESTION residuals: rare PID-reuse test flake, real Actions
  live API unverified). Post-release script-fix review (`0635357`): APPROVE,
  no BLOCKER/HIGH/MEDIUM; LOW was docs sync (fixed in this docs change); one
  optional NIT (case-insensitive ZIP names / single Read loop), no code change.
  Reviewer delta review (`073a5c4`, single-backslash fix): APPROVE; only stale
  docs facts flagged (fixed in this docs update).
- Gate 6 Documentation: affected docs/status/upstream tracking updated, manual
  checklist accurate.
- Gate 7 Owner Handoff: build ready, Git clean/committed locally, simple owner
  run path, honest limitations; manual checks remain the owner's.

## Repair discipline

- On failure/review finding: classify → root-cause → assign → fix → rerun
  relevant checks → re-review if needed. Max three failed attempts on one root
  cause; then stop, involve `researcher`/`architect`, change approach or record
  blocker. Never disable checks, weaken tests or hide warnings to pass.

## Evidence categories for reports

Always separate: automated test result, real-process window-message check,
real GUI capture/check, simulation (e.g. local Update 0.1.0 → local 0.1.1, or
1.1 → 1.2), owner manual check, and unverified scenario.

Known unverified areas (as of 2026-12-28 for the 0.1.1 release candidate;
0.1.0 release/catalog facts remain historical): real version-to-version update
through public releases (only local simulations; public 0.1.0 → 0.1.1 update
untested), full interactive `test-addon-lifecycle.bat` flow (owner clicks),
visual review of the new recovery failure warnings/inline dialog errors
(EN/RU, scales 87–125%), Windows DPI 125/150%, physical Cyrillic/IME, every
RustyFiles UI appearance control individually, forced GPU failure/old Windows
fallback at runtime, ARM64, live-simulation of the RustyFiles hook unavailable
case (source-verified DLL fallback to standard Windows dialog), injected COM
failure modal, standard Windows dialog Unicode/spaces separately.
**11 file-symlink tests skipped locally** (Windows error 1314; need CI or
elevated/symlink-capable run; they fail instead of skipping under `CI`/
`GITHUB_ACTIONS`; not yet observed in CI). EFS/encryption/compression/owner/
SACL preservation not claimed; link-swap/external-change/absent-target races
best-effort; kept temp inherits folder ACL; path comparison for existing files
is exact canonical final path, with ASCII-case-insensitive fallback only for
missing/uncanonicalizable paths. Catalog listing for 0.1.0 is accepted (PR
#7018 merged 2026-12-27T21:05:44Z; 24th of 25 at `b7be8850`/`fc23e843`,
experimental). Fresh upstream audit 2026-12-28: `main` `fc23e843`
("rustyfiles 1.3.5-beta.3"), 15 commits since `b7be8850` with zero net `.rs`
changes, `docs/addons.md` unchanged since `52ab3c6c`, `addons.json`
byte-identical (25 entries, rustypad 24th at index 23, last `dockplay`), no
contract/`look.json` change, no mandatory adaptation. RustyFiles has no
generic add-on settings/editor contract (`has_settings("rustypad") == false`);
default-editor integration is not implemented in 0.1.1.

0.1.1 verification status (release candidate committed locally on `main`,
2026-12-28; version 0.1.1; base commit `50229b4` plus local 0.1.1
review/release commits; local `main` ahead of `origin/main` = `31ceda6` by the
post-0.1.0 local commits; nothing pushed/tagged/released/catalogued):

- **Automated (local):** full `check.bat` (`RUSTYPAD_NO_PAUSE=1`) passed on
  2026-12-28 (fmt/check/clippy/tests/debug+release builds/`cargo audit` 0.23.0
  exit 0 with two allowed warnings). `cargo test` reports **138 passed**;
  **127 tests actually executed** = 81 unit + 24 `file_io` + 16 `recovery` + 6
  `startup`; **11 file-symlink test bodies skipped locally** (error 1314; fail
  under `CI`/`GITHUB_ACTIONS`; not counted as verified). Junction retarget,
  hard-link and the single `ReplaceFileW` preservation test
  (`windows_replace_preserves_hidden_ads_acl_and_creation_time`) passed.
  Independent review: round 1 on base `50229b4` **APPROVE WITH FIXES** (no
  BLOCKER/HIGH), round 2 on the full candidate **APPROVE WITH FIXES** (no
  BLOCKER/HIGH; documentation/wording findings plus optional LOW fingerprint
  hardening); all findings addressed and final delta re-review confirmed before
  the local commit; residual risk: the 11 symlink bodies could not execute
  locally. `resolve_target` captures `logical_path` in the same pass so
  `DiskFingerprint.resolved_target` and `logical_target` come from one
  resolution; `save_as_retargeted_message` strings/pure retarget logic are
  tested, the app branch is code-inspected only and the Save As retarget race
  itself is not automated. `test-recovery-e2e.bat` 8/8. `package.bat` local
  build `dist\rustypad-0.1.1-x64.zip` (6,550,352 bytes, SHA-256
  `fa8bc360...835ab78`, `origin: local-build`, never catalog values).
  `addon-check.bat` Stage A PASS, B/C `[----]`.
- **Live file-dialog checks (2026-12-28, isolated `RUSTYPAD_CONFIG_DIR`;
  evidence in ignored `.agent/reports/live-dialog-*`):** hook ON Open EN/RU +
  Save As EN opened the RustyFiles picker in the running session (owner
  modal, Escape closes, re-enable, app alive); hook OFF via
  `RUSTYFILES_WINDOWS_DIALOG=1` (Open EN/RU, Save As EN) and
  `RUSTYFILES_DIALOG_OFF=1` (Open) showed the standard modern Windows `#32770`
  dialog; Save As new `copy.txt` and overwrite prompt (second Enter); opening an
  existing file by row + Select; Cancel/focus (typing created a snapshot);
  Unicode + spaces folder/files; recovery snapshot during an open Save As
  dialog restored after kill; isolated `RUSTYFILES_CONFIG_DIR`/`_INSTANCE`/
  `_MULTI_INSTANCE` opened a picker-only RustyFiles process with files only in
  the isolated config and normal sessions untouched (proves no env clearing).
  Not live-simulated: hook available but failing helper (DLL fallback
  source-verified), injected COM failure modal (unit-tested), standard Windows
  dialog Unicode/spaces separately. Earlier note that `IFileDialog` was blocked
  was a test-harness artifact.
- **Isolated stand (custom automation in ignored `.agent/`, local fixture):**
  public v0.1.0 install via HTTPS entry, Open with unsaved text/snapshot;
  local update simulation 0.1.0 → 0.1.1 via the local 0.1.1 ZIP
  (`installed.json` 0.1.1, old folder removed, settings bytes/recovery
  preserved); Open 0.1.1 recovery restore; Remove while 0.1.1 ran with unsaved
  text; standalone extracted 0.1.1 restore + Unicode/space save; `look.json`
  live follow after update (dark 27,27,27 → light 255,255,255 ~1.3 s without
  `RUSTYFILES_LOOK`). Local simulation only, **not** a verified public update;
  full interactive `test-addon-lifecycle.bat` not run end to end.
- **Still to verify/do before release:** owner push `main` (the 0.1.1 release
  candidate is committed locally); CI on the pushed commit (confirm the 11
  symlink tests run); tag
  `v0.1.1`; GitHub Actions release (4 assets by `github-actions[bot]`, title
  "rustypad 0.1.1"); verify metadata/hash/size; new VirusTotal link; real
  `prepare-addon-entry.ps1` run (rewrite offline-tested 93/0, 7 scenarios, PS
  5.1 + 7.7.1); replace existing catalog entry in place; PR title
  `rustypad in the add-on list is 0.1.1`; catalog tests rerun; real public
  0.1.0 → 0.1.1 update; owner manual checklist. 0.2.0 "Everyday comfort"
  features and optional `locales` are planned only.
