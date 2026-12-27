# Changelog

All notable changes to rustypad are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added — Autonomous engineering system (OpenCode Desktop)

- Project OpenCode V2 configuration (`opencode.jsonc`): default primary agent
  `orchestrator`, one-level subagent delegation (`experimental.subagent_depth: 1`),
  shared safety permissions and hard-deny publication/destructive-command
  policies.
- Ten engineering roles in `.opencode/agents/` (Engineering Lead orchestrator
  plus nine specialists: upstream guardian, researcher, architect, designer,
  engineer, QA, reviewer, release, docs), eight on-demand skills in
  `.opencode/skills/`, and eleven orchestrator commands in `.opencode/commands/`.
- Ignored local task state (`.agent/`) and documented Upstream-First/API
  verification/quality-gate/repair-loop policies in `AGENTS.md`,
  `docs/AGENT_SYSTEM.md`, `docs/UPSTREAM_TRACKING.md` and the Russian
  `OWNER_GUIDE.md` section "Работа с rustypad через OpenCode Desktop".
- Maximum-autonomy permissions: shared `read`, `shell` (including PowerShell),
  `external_directory`, `webfetch` and `websearch` are allow with no project
  `ask` rules; redundant role shell allowlists were removed, base `.env` read
  asks are overridden, read-only edit denies stay intact, and 35 hard-deny
  policies keep publication, remote mutation and destructive
  history/filesystem/system commands blocked without prompting.

### Fixed — Pre-release data-safety hardening (recovery)

- Removed folder-wide recovery deletion (`recovery::remove_all`); Restore and
  Discard now touch only the offered snapshot via identity-checked
  `remove_record_checked` (canonical `recovery-<pid>-<stamp>.json` name, matching
  JSON `pid`/`stamp`, version 1, exact record equality). Other live/dead
  instances, corrupt, future-version, mismatched, non-canonical and unrelated
  files are preserved. Multiple processes share the recovery folder safely.
- Restore now uses `handoff_restore`: the restored document's new snapshot is
  written and `sync_all`-flushed **before** the offered source is checked and
  removed. A forced kill immediately after Restore keeps the new snapshot; a
  source cleanup I/O error is surfaced and retried without losing the restore;
  a failed handoff write keeps the dialog open with an inline localized error
  (source/document untouched).
- Recovery timing now combines the 900 ms trailing debounce with a single 2 s
  maximum-interval watchdog during continuous typing (bounds loss after a pause
  to ~900 ms and during continuous typing to ≤~2 s on forced termination; no
  leading write on the first keystroke).
- `flush_recovery_sync` runs before every unsaved prompt (window close and
  menu New/Open/Exit), rewriting synced when dirty/failed or the recorded
  snapshot file is missing; successful writes update the recorded path only
  after success. Write/cleanup failures are tracked (previously silent) and
  shown in the status bar, in the unsaved prompt as an extra warning, and as
  inline errors in the recovery dialog. New English/Russian strings:
  `RecoveryStatusFailed`, `RecoveryCleanupFailed`, `RecoveryRestoreFailed`,
  `RecoveryDiscardFailed`, `RecoveryCloseWarning`; `unsaved_message(lang,
  recovery_failed)`.
- Startup now salvages stale temp files from dead processes
  (`cleanup_stale_temps`): a complete valid non-empty dead-owner
  `recovery-<pid>-<stamp>.json.tmp` is promoted when no final snapshot exists or
  the existing final is older; a redundant older temp beside a valid final is
  removed; partial/corrupt/empty/future/mismatched temps and corrupt/future/
  mismatched finals stay untouched; failures are counted and shown as a status
  warning until the next start.
- Discard removes only the offered record (I/O error keeps the dialog open with
  an inline error); Not Now/Escape keeps the snapshot. One dead snapshot is
  offered per start; siblings stay for later starts.

### Added — Pre-release tests and verification scripts

- `tests/recovery.rs` (16 integration tests) with real child processes:
  process liveness, ordering, multi-instance offer/exclusion, Discard/Handoff
  isolation byte-for-byte, forced kill right after Restore, missing/blocked
  source cleanup, empty/collision rejection, retry after blocked handoff write,
  Windows sharing-violation failure counts, corrupt/truncated/future/mismatched/
  non-canonical preservation, stale-temp matrix, sequential handoffs, and an
  isolated add-on Remove/Update filesystem simulation. Total test suite: **115
  tests** (75 unit + 18 `file_io` + 16 `recovery` + 6 `startup`).
- `scripts/test-recovery-e2e.ps1` / `test-recovery-e2e.bat`: automated
  real-process check using Win32 `PostMessageW` window messages in an isolated
  `%TEMP%` config (continuous typing → snapshot, forced kill keeps snapshot,
  Restore handoff before source removal, kill after Restore safe, second
  restore works). Not part of `check.bat`/CI; requires an interactive desktop;
  prints `E2E_RECOVERY_OK`.
- `scripts/test-addon-lifecycle.ps1` / `test-addon-lifecycle.bat`:
  owner-guided semi-automated isolated RustyFiles lifecycle verifier under
  `dist\test-addon` only (Install → Open → Remove with unsaved text → optional
  standalone Restore → local Update simulation 0.1.0→0.1.1), writing
  `lifecycle-report.json` (`origin: local-simulation`). Local simulation only;
  not the public HTTPS release test.

### Fixed — Pre-release CI, release workflow and tooling hardening

- Fixed the previous `.github/workflows/release.yml`, which was invalid YAML
  (a here-string terminator at column 0 inside a `run: |` block).
- Split the release workflow into two least-privilege jobs: `build` (read-only,
  `actions/checkout` with `persist-credentials: false`) validates tag/version/
  commit, requires the tagged commit to be on `main` (compare API `ahead`/
  `identical`) and the remote tag to resolve to `GITHUB_SHA`, verifies
  `Cargo.lock` tracked/unchanged, runs checks/audit/package and uploads a
  5-file `rustypad-release-bundle` artifact; `publish` (only
  `contents: write`, no checkout) verifies the downloaded bundle locally
  without a token, creates and verifies a draft, publishes and re-verifies the
  four assets as `github-actions[bot]`. Publishing is idempotent for a matching
  published release and fail-closed on mismatches/foreign authors/prereleases;
  `gh` commands use `--repo`; no `${{ github.ref_name }}` interpolation into run
  scripts.
- Vetted and pinned four official GitHub actions (checked 2026-12-27 against
  the GitHub API and `action.yml`): `actions/checkout` v4.2.2, `actions/cache`
  v4.2.3, `actions/upload-artifact` v7.0.2, `actions/download-artifact` v8.0.2.
  No third-party actions or repository secrets.
- Pinned `cargo-audit` 0.23.0 in CI (`ci.yml`, `release.yml`), `scripts/setup.ps1`
  and `scripts/check.ps1` (via `scripts/common.ps1`), checking the direct
  `cargo-audit.exe --version` (`cargo-audit 0.23.0`); cache keys end in
  `audit-0.23.0`. `ci.yml` checkout also disables persisted credentials.
- Local package rebuilt after the hardening changes; output stays
  `origin: local-build` and is never catalog provenance.
- Fixed the first real GitHub Actions run finding in the release `publish` job:
  draft-asset verification no longer requires the final public tag download URLs
  (draft assets use draft/untagged URLs); public URLs are verified only after
  publishing. The publish step now emits `::error title=Release publish
  failed::...` with the exact error message. (First run: CI and release `build`
  job passed; clean-history rerun pending owner.)

### Changed — Public repository hygiene

- Owner-only Russian guides (`OWNER_GUIDE.md`, `docs/FIRST_RELEASE.md`,
  `docs/MANUAL_TESTING.md`) are listed in `.gitignore` and kept outside the
  public repository. Public docs, `scripts/addon-check.ps1` required-file
  checks and script messages no longer link to or require them.
- The public `main` history is a clean snapshot without owner guides; the old
  local history is preserved only in the private local branch `local-history`
  (never pushed).

Editor extras (tabs, find/replace, line numbers) remain intentionally frozen
until the 0.1.0 add-on is published and verified in RustyFiles.

## [0.1.0] - 2026-12-27

First add-on-ready release. Not yet accepted into RustyFiles' official catalog;
local package prepared and awaiting public GitHub Actions release.

### Added — RustyFiles add-on integration

- Full `look.json` v1 support: `version`, `theme`, `theme_setting`, `language`,
  `accent`, `font`, `text_percent`, `material`, `glass` (`frost`, `tint`,
  `refraction`, `saturation`, `surface`), and all 16 semantic `colors` with
  `#RRGGBB` / `#RRGGBBAA`, alpha handling and composition over opaque grounds.
- Live `look.json` watcher (500 ms byte comparison, atomic-replacement safe):
  keeps the last valid look through missing, empty, corrupt, temporarily locked
  or future-version files; unchanged looks cause no repaint.
- Path resolution via `RUSTYFILES_LOOK` or two folders above the executable;
  standalone fallback to Windows theme and safe defaults.
- Appearance modes: Follow RustyFiles (default), explicit local theme override
  (System, Light, Dark, Black), and precedence: local override > look.json >
  CLI > system > defaults. Legacy 0.1.0 settings never block following.
- Light, Dark and opaque Black themes built from a shared semantic palette
  matching RustyFiles defaults; interface chrome colours all derive from it.
- Real window materials: Solid, Mica, Mica Alt, Acrylic via DWM system
  backdrops; HyperGlass via pinned `rf-glass` dependency from RustyFiles commit
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8`; fallbacks Black→Solid, no system
  backdrops→Solid, glass failure→Acrylic/Solid; detach on material change/drop.
- Bundled one-line GPUI renderer patch (`vendor/gpui_renderer_d3d11`, Apache-2.0)
  so GPUI content uses the topmost DirectComposition target, allowing `rf-glass`
  to compose behind it (same change as RustyFiles `rf-gpui`).
- Interface font inherited from `look.json` (with installed-font fallback),
  separate monospace editor font, and `text_percent` scaling for 87/93/100/112/
  125% including dynamic measured menus and scaled dialogs/status bar.
- English and Russian localization for menus, settings, buttons, status bar,
  dialogs, warnings, file errors and native dialog labels; live language switch
  without restart or document loss; English fallback for other languages.
- CLI compatibility: `--theme system|light|dark|black`, `--lang <code|system>`,
  `--open <path>`, `--`, spaces/Unicode/Cyrillic/relative paths, unknown flags
  ignored quietly, safe handling of ambiguous unknown argument values.
- Settings moved to `%APPDATA%\rustypad\settings.json` with legacy
  `%APPDATA%\RustyPad\settings.json` read fallback and `RUSTYPAD_CONFIG_DIR`
  test override; no data inside the versioned add-on folder.
- Local recovery snapshots for unsaved text in `%LOCALAPPDATA%\rustypad\recovery`
  (atomic writes, 900 ms debounce, close-request flush, dead-process detection,
  restore into a new untitled modified document) protecting work if RustyFiles
  ends the process during Update/Remove.
- `uninstall` argument intentionally absent: rustypad creates no startup,
  registry, service, task, association or network changes outside its own
  settings/recovery folder.

### Added — packaging, CI, scripts and docs

- Catalog-shaped package: `dist\rustypad-0.1.0-x64.zip` with `rustypad.exe`,
  README, LICENSE, THIRD_PARTY_NOTICES at the ZIP root; SHA-256, exact size,
  256×256 icon copy and local `package-manifest.json` (`origin: local-build`);
  ZIP structure verified by `package.bat`.
- Tag-driven `.github/workflows/release.yml` (push tags `v*.*.*` only): validates
  tag/version/commit, runs fmt/check/clippy/tests/audit, builds/verifies package,
  verifies Cargo.lock unchanged, writes CI metadata (`origin: github-actions`)
  and attaches ZIP, checksum, icon and metadata via GitHub Actions; `main` pushes
  never publish.
- Owner scripts: `package.bat` (catalog ZIP), `test-addon.bat` (isolated copied
  RustyFiles with local manifest/config), `addon-check.bat` (readiness report),
  plus updated `setup.bat`, `run.bat`, `check.bat`, `build.bat`.
- `scripts/prepare-addon-entry.ps1`: verifies public CI release provenance
  (`github-actions[bot]` author/uploader, expected URLs), downloads and checks
  ZIP size/SHA-256/format/icon, writes final `dist\addons-entry.json` and
  minimal `dist\addons.patch` and `dist\addons.json.new`.
- Explicit templates `docs/addons-entry.template.json` and
  `docs/upstream-addons.patch.template` (placeholders only; no invented username,
  URL, hash or size).
- Real screenshots in `docs/screenshots/` for light, dark, black, HyperGlass,
  RustyFiles-glass, Russian settings/About, unsaved dialog.
- Documentation: rewritten README/AGENTS/OWNER_GUIDE/ARCHITECTURE/INTEGRATION/
  PROJECT_STATUS/ROADMAP/MANUAL_TESTING; new ADDON_COMPLIANCE.md,
  ADDON_SUBMISSION.md, RELEASE.md, FIRST_RELEASE.md (Russian).

### Verified locally

- Automated: fmt, check, clippy `-D warnings`, all unit/integration tests,
  debug + release build, cargo audit.
- Real Windows 11 x64 UI captures: light/dark/Black, Mica, Mica Alt, Acrylic,
  HyperGlass over a colourful test window, Russian menu/About/unsaved dialogs,
  text sizes 87–125%, live look changes with unsaved text preserved.
- Real isolated RustyFiles 1.3.5-nightly test copy: install from local isolated
  manifest, Open from add-on card, live Light/Dark/Black/accent/text-size/
  material changes, HyperGlass live switch, Remove while rustypad had unsaved
  text (process ended, add-on folder deleted, settings/recovery preserved),
  recovery restore on standalone relaunch, simulated 0.1.0→0.1.1 local manifest
  update keeping user data.
- Not yet verified: public GitHub repo/CI/tag release, official CI-built
  package/checksum metadata, final HTTPS catalog install, public release update,
  upstream `rf-app` addons_page test with final entry, DPI 125%/150% manual
  display check, physical Cyrillic keyboard input, ARM64 build.
