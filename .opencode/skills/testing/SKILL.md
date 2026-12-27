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
- `package.bat` — builds `dist\rustypad-0.1.0-x64.zip`, `.sha256`,
  `rustypad-256.png`, `package-manifest.json` marked `local-build`.
- `addon-check.bat` — local readiness report (Stage A PASS; B/C expected
  pending before public release).
- `test-addon.bat` — isolated RustyFiles stand (local manifest or
  `-PublicEntry`); `-SkipPackage -PrepareOnly` prepares without launching.
- `test-addon-lifecycle.bat` — owner-guided semi-automated Remove/Update
  lifecycle verifier strictly under `dist\test-addon`; writes
  `dist\test-addon\lifecycle-report.json` (`origin: local-simulation`). Local
  same-bytes 0.1.0→0.1.1 update simulation only. When the update phase offers
  the kept standalone snapshot, press **Not Now / Escape** (Restore/Discard
  consume it and the preservation check fails with an explanation). Full flow
  needs owner clicks.
- `test-recovery-e2e.bat` — automated real-process recovery check against
  `target\release\rustypad.exe` using Win32 `PostMessageW` window messages in
  an isolated `%TEMP%\rustypad-recovery-e2e-<guid>` config (builds release if
  the default exe is missing; `-Exe`, `-TypingMilliseconds`). Requires an
  interactive Windows desktop; **not** part of `check.bat` or CI; not a
  substitute for manual GUI review; exit 0 with final `E2E_RECOVERY_OK` only if
  all checks pass.

Set `RUSTYPAD_NO_PAUSE=1` for non-interactive runs where supported (it only
skips final "press Enter" pauses, not owner clicks in RustyFiles).

## Test layout and current baseline (2026-12-27)

- `src/*.rs` unit tests cover cli, file_io helpers, document cursor, look
  parse/colors/watcher, theme priority/palettes/alpha/glass washes, materials
  fallback table, settings parsing/paths/legacy, i18n completeness/fallback/
  errors + `unsaved_message` recovery warning, recovery roundtrip/corruption/
  identity checks/handoff/stale-temp cleanup/liveness.
- Integration tests: `tests/file_io.rs` (18), `tests/recovery.rs` (16: real
  child PIDs/process liveness, multi-instance offers, byte-identical isolation
  for discard/handoff, forced kill right after Restore, blocked/missing source
  cleanup, rejected empty/collision, handoff-write failure retry, Windows
  sharing-violation failure counts, corrupt/truncated/future/mismatched/
  non-canonical preservation, stale-temp matrix, isolated add-on Remove/Update
  filesystem simulation, sequential handoffs), `tests/startup.rs` (6).
- Current total: **115 tests** (75 unit + 18 `file_io` + 16 `recovery` + 6
  `startup`); pre-release hardening gate passed fmt/check/clippy/tests/debug/
  release/audit. Re-run to confirm current truth instead of assuming counts.
- `cargo audit` (pinned `cargo-audit` 0.23.0): exit 0, no known
  vulnerabilities, two allowed warnings for unmaintained transitive crates
  `paste 1.0.15` (RUSTSEC-2024-0436) and `ttf-parser 0.25.1`
  (RUSTSEC-2026-0192); no fixed versions currently. All scripts check the
  direct binary `cargo-audit.exe --version` (`cargo-audit 0.23.0`); `cargo audit
  --version` prints `cargo-audit-audit 0.23.0`.
- No headless GPUI UI test harness. UI behaviors are verified by real captures/
  manual checks (the owner's local, Git-ignored `docs/MANUAL_TESTING.md`) or the
  real-process window-message script (`test-recovery-e2e.bat`); do not invent
  GUI results.
- Real-process E2E local result: `test-recovery-e2e.bat` passed 8/8 twice on
  2026-12-27 (`E2E_RECOVERY_OK`, temp/process cleanup verified; negative `-Exe`
  path fails cleanly).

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
  verification after a real GitHub Actions release (`docs/RELEASE.md`).
- `addon-check.bat` report: Stage A PASS, B/C pending is expected locally.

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
  live API unverified).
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
real GUI capture/check, simulation (e.g. local Update 0.1.0→0.1.1), owner
manual check, and unverified scenario.

Known unverified areas (as of 2026-12-27): clean-history GitHub Actions
`release.yml` rerun after the draft-URL fix (first run: CI + `build` job passed;
`publish` failed on the fixed draft check; locally validated with YAML/AST/
temp-dir/mock-`gh`),
public HTTPS install/update/remove, final `prepare-addon-entry.ps1` output and
upstream `addons_page` test with the final entry, full interactive
`test-addon-lifecycle.bat` flow (owner clicks), visual review of the new
recovery failure warnings/inline dialog errors (EN/RU, scales 87–125%),
Windows DPI 125/150%, physical Cyrillic/IME, full native dialog visual review,
every RustyFiles UI appearance control individually, forced GPU failure/old
Windows fallback at runtime, ARM64.
