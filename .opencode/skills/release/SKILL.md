---
name: release
description: Release readiness stages, CI/tag workflow, packaging, SHA-256/size metadata, catalog entry rules and absolute prohibition of external publication by agents.
---

# Release and add-on catalog readiness

Use for release, packaging, CI, dependency/toolchain, catalog entry or
publication questions. Read `docs/RELEASE.md`, `docs/PROJECT_STATUS.md`,
`docs/ADDON_COMPLIANCE.md`, and the owner's local, Git-ignored
`docs/FIRST_RELEASE.md` (never commit or publish the owner guides
`OWNER_GUIDE.md`, `docs/FIRST_RELEASE.md`, `docs/MANUAL_TESTING.md`).

## Readiness stages (never merge them)

- **Local Add-on Ready (Stage A)** — local implementation, isolated stand
  checks, local package, tests, docs. rustypad 0.1.0 is here (including the
  pre-release hardening, verified locally).
- **Release Ready (Stage B)** — public GitHub repository exists, real GitHub
  Actions CI passed, the two-job `release.yml` ran on a `vX.Y.Z` tag and
  attached the CI-built official ZIP/metadata to that tag's release as
  `github-actions[bot]`, real SHA-256/size. **In progress:** first public CI and
  release `build` passed on pre-clean history; `publish` draft-URL check fixed
  locally; clean-history rerun pending owner.
- **Submission Ready (Stage C)** — public HTTPS install/open/live look/remove/
  update verified, final `addons.json` entry/patch from real CI metadata,
  upstream `cargo test -p rf-app --lib addons_page --locked` passes with final
  entry, PR ready and owner submits. **Blocked on Stage B.**

Never use a local build hash/size or simulation as official CI provenance.

## Workflow facts (verified/reviewed 2026-12-27)

- `.github/workflows/ci.yml`: on `push` main + `pull_request`, top-level
  `contents: read`, checkout with `persist-credentials: false`, pinned Rust
  1.100.0, cache suffix `audit-0.23.0`, installs/verifies pinned `cargo-audit`
  0.23.0 (direct binary `cargo-audit.exe --version` == `cargo-audit 0.23.0`;
  `cargo audit --version` through Cargo prints `cargo-audit-audit 0.23.0`),
  runs fmt/check/clippy/tests/release build/audit; never publishes.
- `.github/workflows/release.yml` (previous version was invalid YAML — a
  here-string terminator at column 0 inside `run: |`): trigger `push` tags
  `v*.*.*` only; top-level `contents: read`; concurrency `release-<tag>`
  `cancel-in-progress: false`; **two jobs**:
  - `build` (`contents: read`, `windows-latest`, no persisted checkout
    credentials): Rust 1.100.0; cache suffix `audit-0.23.0`; pinned
    `cargo-audit` 0.23.0 install/verify; Validate step (only step with
    `GH_TOKEN`) checks tag regex `^v\d+\.\d+\.\d+$`, `GITHUB_REF_TYPE == tag`,
    `GITHUB_REF == refs/tags/<tag>`, `Cargo.toml` name `rustypad`/version,
    tag == `v<version>`, `HEAD == GITHUB_SHA`, `Cargo.lock` tracked + SHA-256
    recorded, remote tag (`gh api repos/<repo>/commits/<tag>`) == `GITHUB_SHA`,
    compare API `GITHUB_SHA...main` status `ahead` or `identical`
    (behind/diverged/API error fails); fmt/check/clippy/test/audit;
    `scripts\package.ps1` with `RUSTYPAD_NO_PAUSE=1`; robust `Cargo.lock`
    check (tracked, `git diff --exit-code HEAD`, untracked status empty,
    SHA-256 unchanged); creates `dist/release-bundle` with exactly 5 files
    (`rustypad-<version>-x64.zip`, `.sha256`, `rustypad-256.png`,
    `release-metadata.json` with `origin: github-actions`/repository/tag/
    version/commit/run_url/built_at/package/size/sha256/icon, `release-notes.md`)
    after hash/size/icon/ZIP-root checks; uploads `rustypad-release-bundle` via
    `actions/upload-artifact` (`if-no-files-found: error`).
  - `publish` (`needs: build`, `permissions: contents: write` only,
    `windows-latest`, **no checkout**, 3 steps): `actions/download-artifact`
    downloads the bundle; local verification with **no token** (tag/version,
    exact 5 files, metadata fields incl. exact run URL, ZIP size/SHA-256/
    `.sha256` line, ZIP root entries exactly `LICENSE`, `README.md`,
    `THIRD_PARTY_NOTICES.md`, `rustypad.exe`, no nested paths, MZ header, icon
    256×256, non-empty notes; never executes downloaded files); final step
    (`GH_TOKEN` only here): recompute 4 asset hashes/sizes, verify remote tag
    == `GITHUB_SHA`, find existing release via GraphQL
    `repository.release(tagName){databaseId isDraft}` + REST by id:
    - published release must be authored by `github-actions[bot]`, not
      prerelease, have matching tag and exactly 4 assets with
      `state == uploaded`, uploader `github-actions[bot]`, local sizes, digest
      `sha256:<local>` (or authenticated download+hash fallback) and expected
      `browser_download_url`; then print URL and exit 0 **without mutation**;
      any mismatch or foreign author/prerelease fails closed;
    - existing bot draft is deleted **by release id** (`gh api -X DELETE
      repos/.../releases/<id>`, never the tag) and recreated; foreign draft
      refused;
    - `gh release create <tag> --repo <repo> --verify-tag --draft --title ...
      --notes-file <bundle>/release-notes.md <4 assets>`, re-verify draft,
      `gh release edit <tag> --repo <repo> --draft=false`, re-verify published
      and print `html_url`.
    `--repo` on every `gh release` command; no `${{ github.ref_name }}`
    interpolation into run scripts.
  - Rerun caveat: **never full "Re-run all jobs" after a release is
    published** — the ZIP is rebuilt with new timestamps/hash, so the publish
    job fails closed without mutating; a publish-only rerun with the original
    artifact is a no-op; if the artifact expired a publish-only rerun cannot
    download it. Tags and published releases are never deleted. Release notes
    travel only inside the workflow artifact.
- Vetted official GitHub actions only (checked 2026-12-27 via GitHub API +
  `action.yml`; no third-party actions, no repository secrets):
  - `actions/checkout` v4.2.2 — `11bd71901bbe5b1630ceea73d27597364c9af683`
  - `actions/cache` v4.2.3 — `5a3ec84eff668545956fd18022155c47e93e2684`
  - `actions/upload-artifact` v7.0.2 —
    `cf430e030ddbb5b0abf93d22962f4752f3646cd9` (node24)
  - `actions/download-artifact` v8.0.2 —
    `9000827ccba6bdab643e8b6fd33ac0654aef8333` (node24; same-run runtime
    artifact token, so `publish` needs only `contents: write`)
  Do not re-pin or float tags without a separate reviewed change that
  re-verifies SHA/action inputs/runtime.
- `scripts/package.ps1` / `package.bat`: builds release exe, ZIP root contains
  `rustypad.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`; no nested
  folder, source, debug files, target/logs/tests/settings; verifies MZ header,
  no forbidden entries, SHA-256, exact size, 256×256 icon; writes local
  `package-manifest.json` (`origin: local-build`). `dist/` is ignored by Git.
- Local owner tooling: `scripts/common.ps1` `$RequiredCargoAuditVersion =
  '0.23.0'`, `Find-CargoAudit` prefers `%USERPROFILE%\.cargo\bin\cargo-audit.exe`
  then PATH, `Get-CargoAuditVersion` checks the direct binary; `setup.ps1`
  installs/replaces with `--version 0.23.0 --force`; `check.ps1` runs audit
  only with 0.23.0 and reports failure with "run setup.bat" otherwise.
- `scripts/prepare-addon-entry.ps1`: accepts only a real public release;
  verifies release author and asset uploaders `github-actions[bot]`, asset
  names/URLs, `release-metadata.json` `origin: github-actions` and matching
  values, downloaded ZIP size/SHA-256 vs asset/metadata/`.sha256`, ZIP shape and
  256×256 icon; fetches upstream `addons.json`, appends only rustypad entry,
  verifies others unchanged; writes `dist\addons-entry.json`, `dist\addons.patch`,
  `dist\addons.json.new`. It must refuse local builds/placeholders.
- Catalog entry fields: `id`, `name`, `version`, `license`, `by`, `author`,
  `experimental`, `source`, `files.x64` {`url`,`sha256`,`size`}, optional
  `uninstall` only if needed, `icon` (HTTPS PNG/ICO/SVG), `summary`,
  `description`, `usage` in English, optional `screenshots` HTTPS URLs.
  rustypad changes nothing outside its own folder/settings, so **no
  `uninstall`** field/argument. Templates live in `docs/addons-entry.template.json`
  and `docs/upstream-addons.patch.template` (placeholders only).
- Upstream catalog test before PR: in a separate RustyFiles copy with final
  entry in `addons.json`, run `cargo test -p rf-app --lib addons_page --locked`
  (template entry previously passed 11/11; rerun with final real entry).
- Verification status: locally validated (PyYAML parse of both workflows;
  structural checks; PS 5.1 + pwsh AST of all embedded run blocks; temp-dir
  metadata/bundle step with real local package + negative cases; local bundle
  verification; mocked `gh` publish scenarios incl. fresh publish, idempotent
  no-op, digest mismatch, bot draft replaced by id, foreign author/prerelease/
  uploader/tag SHA/URL failures). **First real GitHub Actions run 2026-12-27
  (pre-clean history):** CI success; release `build` success (5-file bundle
  artifact uploaded); `publish` downloaded/verified bundle then failed on a
  draft-asset public-URL check (draft assets use draft/untagged URLs). Fixed
  locally: draft check skips public tag URLs (verified after publish) and the
  publish step emits `::error title=Release publish failed::...`. Clean-history
  rerun pending owner (delete/recreate repo without owner guides, push clean
  `main` + tag; if 403, set repo Workflow permissions to read/write).

## Packaging and lifecycle checks (local, not public provenance)

- `package.bat` output is local-only; never catalog provenance.
- `test-addon.bat`: isolated stand under `dist\test-addon` (copied RustyFiles,
  local manifest or `-PublicEntry`, isolated configs).
- `test-addon-lifecycle.bat` (`scripts/test-addon-lifecycle.ps1`):
  owner-guided semi-automated isolated verifier under `dist\test-addon` only:
  Install 0.1.0 → Open → typed unsaved text → snapshot in isolated
  `rustypad-config\recovery` → Remove while running (process ends, addon folder
  removed, `look.json` and settings/recovery survive) → optional standalone
  Restore (its new snapshot is **kept on purpose**) → Update simulation using a
  byte-identical `rustypad-0.1.1-x64.zip` and the single rewritten manifest
  `dist\test-addon\addons.json` → `installed.json` 0.1.1, identical exe hash,
  old folder removed unless an old process still runs (upstream best-effort;
  NOTE), config/recovery preserved → optional Open. Options `-SkipPackage`,
  `-SkipRecoveryCheck`, `-TimeoutSeconds`, `-PollMilliseconds`,
  `-RustyFilesExe`. Writes `dist\test-addon\lifecycle-report.json`
  (`origin: local-simulation`). **Caveat:** during the update phase (and
  optional 0.1.1 Open), if the recovery dialog for the kept standalone snapshot
  appears, press **Not Now / Escape** — not Restore/Enter or Discard (they
  consume the kept snapshot and the preservation check fails with an
  explanation; rerun). Local simulation only; full interactive flow NOT yet run
  by agents (owner clicks).
- `test-recovery-e2e.bat` (`scripts/test-recovery-e2e.ps1`): automated
  real-process recovery check using Win32 window messages in an isolated temp
  config; requires an interactive desktop; not in `check.bat`/CI; 8/8 passed
  twice locally (`E2E_RECOVERY_OK`); not a substitute for manual GUI review.

## Prohibitions (owner-only external actions)

Agents must **never** run `git push`, force-push, send tags, `gh repo create`,
`gh pr create`, `gh release create/upload`, `cargo publish`, create public
repositories, contact maintainer, or equivalent API/script/network actions.
The owner alone pushes commits/tags, creates repos and releases, runs
`prepare-addon-entry.ps1` (uses GitHub API), and submits PRs. Policies hard-deny
direct commands (35 hard denies), but shell is not a full sandbox: instructions
and owner control are also required. Never claim binaries are code-signed.

## Current dependency/audit facts (2026-12-27)

- Rust 1.100.0 pinned; GPUI 0.3.0 / gpui_platform 0.3.0 / gpui-component 1.1.0
  / windows 0.62.2; `rf-glass` pinned to RustyFiles rev `d8a815d...`.
- `cargo audit` (pinned cargo-audit 0.23.0): no known vulnerabilities; two
  unmaintained transitive crate warnings (`paste 1.0.15`, `ttf-parser 0.25.1`)
  with no fixed versions; do not auto-upgrade the whole dependency tree.
- Upstream fresh check 2026-12-27: RustyFiles `main`
  `11c2033d1ac856f548b64429a601d7ed9e0a987b`; no add-on contract changes;
  Remove uses `TerminateProcess(handle, 1)`, Update does not kill a running old
  generic add-on; latest stable `v1.3.4`. See `docs/UPSTREAM_TRACKING.md`.
