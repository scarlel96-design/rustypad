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
  checks, local package, tests, docs. rustypad 0.1.0 passed (including the
  pre-release hardening, verified locally). **0.1.1 — Fixes and integration**
  (current repository version 0.1.1, release candidate committed locally on
  `main`: base commit `50229b4` plus local 0.1.1 review/release commits; local
  `main` ahead of `origin/main` = `31ceda6` by the post-0.1.0 local commits;
  nothing pushed/tagged/released/catalogued) passed local Stage A evidence:
  full `check.bat` passed; `cargo test` reports **138 passed**, **127 tests
  actually executed** = 81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`;
  **11 file-symlink test bodies skipped locally** (non-admin, error 1314; not
  counted as verified; must run on CI or a symlink-capable machine),
  `test-recovery-e2e.bat` 8/8, `package.bat` local build
  (`dist\rustypad-0.1.1-x64.zip`, 6,579,007 bytes, SHA-256
  `07595d81...f7f9967`, local-only), `addon-check.bat` Stage A PASS (B/C
  `[----]`), live dialog matrix, isolated stand local update simulation,
  rewritten `prepare-addon-entry.ps1` offline-tested 93/0 (7 scenarios, PS 5.1
  + 7.7.1). Independent review: round 1 on base `50229b4` **APPROVE WITH
  FIXES** (no BLOCKER/HIGH; MEDIUM retarget-to-missing-target bug, MEDIUM
  stale 0.1.0/0.2.0 version/docs, LOW/NIT items); round 2 on the full candidate
  **APPROVE WITH FIXES** (no BLOCKER/HIGH; documentation/wording findings plus
  optional LOW fingerprint hardening); all findings addressed and final delta
  re-review confirmed before the local commit; no broader approval is claimed.
- **Release Ready (Stage B)** — public GitHub repository exists, real GitHub
  Actions CI passed, the two-job `release.yml` ran on a `vX.Y.Z` tag and
  attached the CI-built official ZIP/metadata to that tag's release as
  `github-actions[bot]`, real SHA-256/size. **Done for 0.1.0 (2026-12-27):**
  clean-history public repo `thebefast6239/rustypad` (`main` = 3 commits, tag
  `v0.1.0` = `31ceda6`), CI run `52125419364` success, Release run
  `52125424062` both jobs success, release `v0.1.0` published with 4 assets
  (ZIP 6,528,740 bytes, SHA-256
  `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`).
  **0.1.1 is NOT Stage B yet:** local `main` is ahead of `origin/main`
  (`31ceda6`) by the post-0.1.0 local commits; no push/tag/release.
- **Submission Ready (Stage C)** — public HTTPS install/open/live look/remove
  verified, final `addons.json` entry/patch from real CI metadata, upstream
  `cargo test -p rf-app --lib addons_page --locked` passed with final entry
  (13/13 at `f93bce69` and `c34d2e7c`; earlier 13/13 at `fc08c41`). **Complete
  / accepted for 0.1.0:** PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) merged by
  `gelenmedya` on 2026-12-27T21:05:44Z (merge commit `c4f5c954`; head
  `f7e915ac`; only `addons.json`, +27/-0); `rustypad` 0.1.0 is listed in
  upstream `addons.json` as a community add-on marked **experimental** (24th of
  25 entries at verified `main` `b7be8850` and unchanged `addons.json` at the
  2026-12-28 audit `fc23e843`, last `dockplay`). Maintainer commit `471d0a4c`
  reformatted only whitespace (6→2 spaces) and apostrophe escaping; parsed JSON
  identical. `docs/ADDON_SUBMISSION.md` keeps the historical 0.1.0 record and
  the 0.1.1 update draft. Version-to-version update from a second public
  release remains untested (local simulations only). **0.1.1 is NOT Stage C
  yet:** rewritten `prepare-addon-entry.ps1` offline-tested only; no new
  VirusTotal link, catalog PR or catalog-test rerun. RustyFiles has no generic
  add-on settings/editor contract; default-editor integration is not
  implemented in 0.1.1 (manual workaround only; see `docs/INTEGRATION.md`
  §3.2).

## Updating the listed add-on for 0.1.1 (release candidate; not done yet)

Status 2026-12-28: version 0.1.1 is set in `Cargo.toml`, `Cargo.lock` root and
`assets/windows/rustypad.rc`; COM dialogs/optional picker, save safety and
review fixes are committed locally on `main` (base commit `50229b4` plus local
0.1.1 review/release commits). Full `check.bat` passed locally: `cargo test`
reports 138 passed, **127 tests actually executed** = 81 unit + 24 `file_io` +
16 `recovery` + 6 `startup`, **11 file-symlink bodies skipped locally** (not
counted as verified). Independent review: round 1 **APPROVE WITH FIXES** on
base `50229b4`; round 2 **APPROVE WITH FIXES** on the full candidate (no
BLOCKER/HIGH; documentation/wording findings plus optional LOW fingerprint
hardening); all findings addressed and final delta re-review confirmed before
the local commit; no broader approval is claimed. Local `main` is ahead of
`origin/main`; nothing pushed/tagged/released/catalogued.
`prepare-addon-entry.ps1` is rewritten to replace the existing entry in place
(offline-tested 93/0; real run pending the public release).

- Owner pushes `main`; confirm CI is green on the pushed commit (the 11
  file-symlink tests are expected to execute there, not skip; not yet
  observed). Owner pushes tag `v0.1.1`; the tag-triggered
  `release.yml` (unchanged) builds/publishes the new ZIP/assets as
  `github-actions[bot]` (never upload by hand; never full-rerun after publish;
  keep `v0.1.0` immutable). The workflow titles the release "rustypad 0.1.1".
- **Replace** the existing `rustypad` entry in `addons.json` in place: new
  `version`, release URL, SHA-256 and size — do not append a duplicate. Run
  the rewritten `scripts/prepare-addon-entry.ps1` against the real release
  (fetches the latest upstream `main`; it moves fast), inspect
  `dist\addons-entry.json`, `dist\addons.json.new`, `dist\addons.patch`,
  verify only the existing entry changed and `git apply --check` passes; the
  stale 0.1.0 `dist\` artifacts must not be used.
- Include a **new VirusTotal scan link** for the new ZIP in the PR (owner
  uploads the published ZIP to VirusTotal; the script does not create the
  link). Maintainer: "change the version, link, SHA-256 and size in the entry
  and put the new VirusTotal link in the pull request"; `docs/addons.md` lines
  36–38 require source review + CI ZIP SHA-256 + VirusTotal scan before an
  update.
- PR title per `docs/addons.md` (~line 166): **`rustypad in the add-on list is
  0.1.1`**. Change only `addons.json` in the PR. English description draft in
  `docs/ADDON_SUBMISSION.md`.
- Rerun `cargo test -p rf-app --lib addons_page --locked` (+
  `who_made_an_addon`) in a separate clone with the updated entry; verify
  `git apply --check`/`git apply`.
- After 0.1.1 is public, verify a **real public 0.1.0 → 0.1.1 update** in an
  isolated stand (still untested; the 2026-12-28 stand update used the local
  ZIP and is a local simulation).
- Maintainer requests implemented in 0.1.1 (not yet released/catalogued):
  symlink/junction resolution + `ReplaceFileW` permission/attribute
  preservation with regression tests (single Windows preservation test
  `windows_replace_preserves_hidden_ads_acl_and_creation_time` asserts hidden +
  system plus DACL/ADS/creation time; `resolve_target` captures `logical_path`
  in the same pass so both fingerprint fields come from one resolution; the
  Save As retarget race strings/pure retarget logic are tested, the app branch
  is code-inspected only and the race itself is not automated); COM
  `IFileOpenDialog`/`IFileSaveDialog` dialogs with optional RustyFiles picker.
  Known gaps: 11 file-symlink test bodies not executed locally (need
  CI/symlink-capable run); EFS/owner/SACL not claimed; no Settings/editor
  integration.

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
- `scripts/prepare-addon-entry.ps1` (**rewritten in 0.1.1**; earlier fixes
  `0635357` + `073a5c4`): accepts only a real public release; verifies release
  author and asset uploaders `github-actions[bot]`, asset names/URLs,
  `release-metadata.json` `origin: github-actions` and matching values,
  downloaded ZIP size/SHA-256 vs asset/metadata/`.sha256`, ZIP shape (exactly
  the 4 expected root names `LICENSE`, `README.md`, `THIRD_PARTY_NOTICES.md`,
  `rustypad.exe`; no nested/extra/missing files; `rustypad.exe` MZ signature)
  and 256×256 icon. **0.1.1 replace-in-place behavior:** fetches the latest
  upstream `addons.json`, requires exactly one `rustypad` entry, replaces it
  in place (version, `files.x64.url`/`sha256`/`size`, release-layout `icon` /
  version-tag `screenshots` URLs), preserves unrelated entries, formatting,
  key order and other fields (`author`, `by`, `experimental`, `source`,
  `summary`, `description`, `usage`, `locales`, extra fields), validates
  parsed semantics and byte identity outside the entry, writes
  `dist\addons-entry.json` (exact updated entry slice),
  `dist\addons.json.new`, `dist\addons.patch`, validates patch lines inside the
  entry and `git apply --check`/`git apply` byte equality, fails on
  missing/duplicate entry or unchanged catalog. Optional
  `-UpstreamAddonsPath` is offline verification only (provenance still
  requires the public GitHub release). Offline mock test against the audit
  `addons.json`: **93 PASS / 0 FAIL across 7 scenarios** under PS 5.1 and
  7.7.1 (valid update; missing fails; duplicate fails; extra
  fields/locale/arm64 preserved; already up to date fails; malformed JSON
  fails; temp artifacts cleaned). **Real 0.1.1 network run not done** (release
  not published). The stale 0.1.0 `dist\` artifacts must not be reused.
  Historical 0.1.0 run: plain invocation exit 0 against `v0.1.0` produced
  `dist\addons-entry.json` 2,699 B (SHA-256
  `f13bddbcd1a7f473571539ddb33a8fff1da22211994b07f89765ae621a183e1f`),
  `dist\addons.patch` 3,165 B (SHA-256
  `ac9c4f8ae346d64496a8d245d79a4e0f60683547397e89df5bee605d5c9ac235`; 38 lines,
  hunk `@@ -789,6 +789,33 @@`, 27 added data lines, 0 removed) and
  `dist\addons.json.new` 90,073 B (SHA-256
  `b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06`; 24
  entries), appended after `rusty-rdc`; applied cleanly at `f93bce69` and
  `c34d2e7c` (upstream `addons.json` 23 entries, 87,291 B, SHA-256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`) and was
  merged as PR #7018 (merge `c4f5c954`, 2026-12-27T21:05:44Z); maintainer
  commit `471d0a4c` reformatted spacing/apostrophes only; upstream
  `addons.json` at `fc23e843`/`b7be8850` has 25 entries (`rustypad` 24th,
  index 23, last `dockplay`). CRLF-safe for Windows PowerShell 5.1 +
  `core.autocrlf=true` (`0635357`); single backslashes in
  `description`/`usage` paths (`073a5c4`).
- Catalog entry fields: `id`, `name`, `version`, `license`, `by`, `author`,
  `experimental`, `source`, `files.x64` {`url`,`sha256`,`size`}, optional
  `uninstall` only if needed, `icon` (HTTPS PNG/ICO/SVG), `summary`,
  `description`, `usage` in English, optional `screenshots` HTTPS URLs, and
  upstream added an optional `locales` map (2026-12-27; English fallback,
  unused by rustypad 0.1.0). rustypad changes nothing outside its own
  folder/settings, so **no `uninstall`** field/argument. Templates in
  `docs/addons-entry.template.json` and `docs/upstream-addons.patch.template`
  are historical/illustrative placeholders only, kept because `addon-check.ps1`
  requires the files; not submittable (patch template no longer applies to
  current upstream `main`).
- Upstream catalog test: in a separate RustyFiles copy with the final entry in
  `addons.json`, run `cargo test -p rf-app --lib addons_page --locked`.
  With the FINAL regenerated entry/artifacts at `f93bce69` and `c34d2e7c`
  (temp shallow clones, only `addons.json` changed, 23 existing entries
  unchanged/24 total): **13 passed, 0 failed, 0 ignored** at both (2889 filtered
  out at `f93bce69`, compile 10m45s; 2892 at `c34d2e7c`); supplementary
  `who_made_an_addon` 1 passed at both; only pre-existing upstream warnings.
  Earlier at `fc08c41` with previous wording: 13/13 (2879 filtered out;
  historical). Generic catalog/list/search/logo/locale tests; they do not assert
  rustypad-specific URL/SHA-256/size. PR #7018 merged afterwards; rerun these
  tests with the updated entry for the next version.
- Verification status: locally validated (PyYAML parse of both workflows;
  structural checks; PS 5.1 + pwsh AST of all embedded run blocks; temp-dir
  metadata/bundle step with real local package + negative cases; local bundle
  verification; mocked `gh` publish scenarios incl. fresh publish, idempotent
  no-op, digest mismatch, bot draft replaced by id, foreign author/prerelease/
  uploader/tag SHA/URL failures). **Clean-history public runs 2026-12-27:**
  only 2 runs on the clean repo, both success — CI run `52125419364` (push
  `main`, `31ceda6`) and Release run `52125424062` (tag `v0.1.0`, `31ceda6`;
  `build` job `161179747478` success, `publish` job `161186198280` success).
  Release `v0.1.0` (id `499676540`) published 2026-12-27T15:06:22Z by
  `github-actions[bot]` with 4 assets (ZIP, `.sha256`, `rustypad-256.png`,
  `release-metadata.json`). The earlier publish draft-URL check bug was fixed
  (`3d5cb91`) and confirmed live. Old pre-clean runs (`52118822362`/
  `52118855807`) are historical only, not provenance. Post-tag local commits on
  `main` (`0635357`, `073a5c4`, `2f50c1d`, `d674dd6`, `50229b4` and the 0.1.1
  review/release work) are not in the 0.1.0 archive; at the 0.1.0 release local
  `main` (`2f50c1d`) was 3 commits ahead of `origin` (now ahead of
  `origin/main` by the post-0.1.0 local commits; not pushed).
  Controls at `073a5c4`: fmt/clippy/tests (115 passed) exit 0; script PS 5.1 +
  pwsh 7.7.1 AST parse OK (18,472 B, UTF-8 BOM, 311 CRLF); `git diff --check`
  clean; reviewer delta review APPROVE (only stale docs facts flagged).

## Packaging and lifecycle checks (local, not public provenance)

- `package.bat` output is local-only; never catalog provenance.
- `test-addon.bat`: isolated stand under `dist\test-addon` (copied RustyFiles,
  local manifest or `-PublicEntry`, isolated configs).
- `test-addon-lifecycle.bat` (`scripts/test-addon-lifecycle.ps1`):
  owner-guided semi-automated isolated verifier under `dist\test-addon` only.
  It derives the current version from `Cargo.toml` and simulates the next patch
  version with the same bytes (currently 0.1.1 → 0.1.2; previously 0.1.0 →
  0.1.1): Install current → Open → typed unsaved text → snapshot in isolated
  `rustypad-config\recovery` → Remove while running (process ends, addon folder
  removed, `look.json` and settings/recovery survive) → optional standalone
  Restore (its new snapshot is **kept on purpose**) → Update simulation using a
  byte-identical next-version ZIP and the single rewritten manifest
  `dist\test-addon\addons.json` → `installed.json` next version, identical exe
  hash, old folder removed unless an old process still runs (upstream
  best-effort; NOTE), config/recovery preserved → optional Open. Options
  `-SkipPackage`, `-SkipRecoveryCheck`, `-TimeoutSeconds`,
  `-PollMilliseconds`, `-RustyFilesExe`. Writes
  `dist\test-addon\lifecycle-report.json` (`origin: local-simulation`).
  **Caveat:** during the update phase (and optional Open), if the recovery
  dialog for the kept standalone snapshot appears, press **Not Now / Escape** —
  not Restore/Enter or Discard (they consume the kept snapshot and the
  preservation check fails with an explanation; rerun). Local simulation only;
  full interactive flow NOT yet run by agents/owner (owner clicks).
- `test-recovery-e2e.bat` (`scripts/test-recovery-e2e.ps1`): automated
  real-process recovery check using Win32 window messages in an isolated temp
  config; requires an interactive desktop; not in `check.bat`/CI; 8/8 passed
  locally on 2026-12-27 (twice) and again 8/8 on 2026-12-28 for the 0.1.1
  candidate (`E2E_RECOVERY_OK`); not a substitute for manual GUI review.
- **0.1.1 candidate isolated stand (2026-12-28, custom automation in ignored
  `.agent/`, local fixture):** public 0.1.0 install via HTTPS entry, Open with
  unsaved text/snapshot; local update simulation 0.1.0 → local 0.1.1 ZIP
  (`installed.json` 0.1.1, old folder removed, `settings.json` bytes and
  recovery preserved); Open 0.1.1 recovery offer/restore; Remove while 0.1.1
  ran with unsaved text (process ended, addon folder removed, settings/recovery
  preserved); standalone extracted 0.1.1 restore + Unicode/space file save;
  look.json live follow after update (dark 27,27,27 → light 255,255,255 ~1.3 s
  without `RUSTYFILES_LOOK`). **Local simulation only — not a verified public
  0.1.0 → 0.1.1 update**; full `test-addon-lifecycle.bat` not run end to end.
- Public HTTPS verification (2026-12-27 0.1.0, `test-addon.ps1 -SkipPackage
  -PublicEntry dist\addons-entry.json`, isolated copy of installed RustyFiles
  `1.3.5-nightly.20261225.g71619f2`, main RustyFiles untouched): real add-on
  card install with SHA-256 check and logo fetch, exactly 4 installed files,
  `installed.json` 0.1.0; Open with `--theme system --lang system` +
  `RUSTYFILES_LOOK`; live look dark/mica → light/solid → dark/mica within ~1 s
  preserving unsaved text; Remove with unsaved text (window gone ~5 s, recovery
  snapshot preserved; two runtime-locked files remained on disk after remove
  because the process was exiting — upstream nuance, not data-safety); standalone
  Restore restored exact text via handoff. **Not tested:** real public
  version-to-version update (only local simulations, including the 0.1.1
  stand); full interactive `test-addon-lifecycle.bat` remains owner-manual.

## Prohibitions (owner-only external actions)

Agents must **never** run `git push`, force-push, send tags, `gh repo create`,
`gh pr create`, `gh release create/upload`, `cargo publish`, create public
repositories, contact maintainer, or equivalent API/script/network actions.
The owner alone pushes commits/tags, creates repos and releases, runs
`prepare-addon-entry.ps1` (uses GitHub API), and submits PRs. Policies hard-deny
direct commands (35 hard denies), but shell is not a full sandbox: instructions
and owner control are also required. Never claim binaries are code-signed.

## Current dependency/audit facts (2026-12-28)

- Rust 1.100.0 pinned; GPUI 0.3.0 / gpui_platform 0.3.0 / gpui-component 1.1.0
  / windows 0.62.2; `rf-glass` pinned to RustyFiles rev `d8a815d...`.
- 0.1.1 release candidate (2026-12-28; `Cargo.toml`, `Cargo.lock` root and
  `assets/windows/rustypad.rc` 0.1.1; third-party pins unchanged): `windows`
  features are `Win32_Foundation`, `Win32_Globalization`, `Win32_Graphics_Dwm`,
  `Win32_Security`, `Win32_Security_Authorization` (DACL test),
  `Win32_System_Com`, `Win32_System_Registry`, `Win32_Storage_FileSystem`,
  `Win32_System_Threading`, `Win32_UI_Shell`, `Win32_UI_Shell_Common`;
  `Win32_UI_Controls_Dialogs` removed. `windows` stays 0.62.2; no new crates.
- `cargo audit` (pinned cargo-audit 0.23.0): no known vulnerabilities; two
  unmaintained transitive crate warnings (`paste 1.0.15`, `ttf-parser 0.25.1`)
  with no fixed versions; do not auto-upgrade the whole dependency tree.
  Re-confirmed in the full `check.bat` run on 2026-12-28: exit 0, same two
  allowed warnings.
- Upstream fresh audit **2026-12-28** (`upstream-guardian`, full details in
  ignored `.agent/reports/upstream-audit-0.1.1.md`): `main` =
  `fc23e84318373ce685a0fcde589f24454ef63ece` (2026-12-27T22:10:11Z, "rustyfiles
  1.3.5-beta.3"); 15 commits since `b7be8850`, **zero net `.rs` changes**
  (translations, macOS Cyberduck drop fix, version bump, merge).
  `docs/addons.md` unchanged since `52ab3c6c` (169 lines, SHA-256
  `6A2FBFCAB3E8F999A7EA52772FCC31699C638206C9E37D0DD1B43874F5616517`);
  `addons.json` byte-identical to baseline (91,383 bytes, SHA-256
  `8B12196161B279E9A8B32EF2B3DF460C39366C87744B5CA5CAE0B193E944C660`, 25
  entries, `rustypad` 24th index 23, last `dockplay`); latest stable `v1.3.4`,
  latest prerelease `v1.3.5-beta.3` (id 500077607, published
  2026-12-27T22:32:57Z); workspace version `1.3.5-beta.3`; `rf-gpui` pin
  `99997d0a...` unchanged; `rf-glass` source unchanged. No add-on contract or
  `look.json` change; no mandatory adaptation. **No generic add-on settings or
  editor registration:** settings are hardcoded for five first-party add-ons;
  `has_settings("rustypad") == false`; default-editor integration requires
  upstream changes and is not in 0.1.1 (manual `text_editor_path` workaround;
  see `docs/INTEGRATION.md` §3.2). Picker hook is a per-user COM hook (not a
  documented add-on API); rustypad 0.1.1 uses COM dialogs and **does not modify
  its environment** (the earlier clearing of `RUSTYFILES_CONFIG_DIR`/
  `RUSTYFILES_INSTANCE`/`RUSTYFILES_MULTI_INSTANCE` was removed; leaves
  `RUSTYFILES_LOOK` untouched). Live dialog matrix on 2026-12-28: hook ON
  picker (Open EN/RU, Save As EN), hook OFF standard `#32770` dialog
  (`RUSTYFILES_WINDOWS_DIALOG=1`, `RUSTYFILES_DIALOG_OFF=1`), Save As
  new/overwrite, existing file by row, Cancel/focus, Unicode + spaces, recovery
  during dialog, isolated-env picker-only process; not live-simulated: hook
  available with failing helper (source-verified DLL fallback), injected COM
  failure (unit-tested), standard dialog Unicode/spaces separately.
  Installed main RustyFiles observed earlier as
  `1.3.5-nightly.20261227.ga6a400d` (isolated test copy
  `20261225.g71619f2`). Earlier 2026-12-27 checks: `fc08c41`, `b7be8850`,
  identical at 21:48–21:51 UTC.
- Local test suite in the 0.1.1 candidate (2026-12-28): full `check.bat`
  (`RUSTYPAD_NO_PAUSE=1`) passed (fmt/check/clippy/tests/debug+release
  builds/`cargo audit` 0.23.0 exit 0 with two allowed warnings); `cargo test`
  reports **138 passed**, **127 tests actually executed** = 81 unit + 24
  `file_io` + 16 `recovery` + 6 `startup`, with **11 file-symlink test bodies
  skipped locally** (non-admin, Windows error 1314; explicit `SKIP`; they fail
  instead of skipping under `CI`/`GITHUB_ACTIONS`; not counted as verified).
  Run them on CI or a Developer Mode/elevated machine before release (not yet
  observed in CI). Junction retarget, hard-link and the single `ReplaceFileW`
  preservation test (`windows_replace_preserves_hidden_ads_acl_and_creation_time`)
  passed. Independent review: round 1 on base `50229b4` **APPROVE WITH FIXES**,
  round 2 on the full candidate **APPROVE WITH FIXES** (no BLOCKER/HIGH;
  documentation/wording findings plus optional LOW fingerprint hardening); all
  findings addressed and final delta re-review confirmed before the local
  commit; residual risk: the 11 symlink bodies could not execute locally.
  `save_as_retargeted_message` strings and pure retarget logic are tested; the
  Save As retarget race app branch is code-inspected only and the race itself
  is not automated. `test-recovery-e2e.bat` 8/8; local
  package `dist\rustypad-0.1.1-x64.zip` 6,579,007 bytes, SHA-256
  `07595d8175e88413dd02688d95125ce7c220bc694c51a028ac467ca47f7f9967`
  (local-only, never catalog values); `addon-check.bat` Stage A PASS, B/C
  `[----]`; rewritten `prepare-addon-entry.ps1` offline-tested 93 PASS/0 FAIL
  (7 scenarios, PS 5.1 + 7.7.1), real run pending release.
- Pending release/catalog steps: owner push of `main`, CI green, tag
  `v0.1.1` (owner), verify GitHub Actions release (4 assets by
  `github-actions[bot]`, title "rustypad 0.1.1", metadata hash/size), new
  VirusTotal link, real `prepare-addon-entry.ps1` run (replace existing entry),
  catalog tests rerun, PR titled `rustypad in the add-on list is 0.1.1`,
  real public 0.1.0 → 0.1.1 update verification, owner manual checklist.
