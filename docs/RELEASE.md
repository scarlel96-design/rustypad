# Release process

This document describes the technical release flow for rustypad. The owner's
Russian step-by-step guide (`docs/FIRST_RELEASE.md`, like `OWNER_GUIDE.md` and
`docs/MANUAL_TESTING.md`) is kept locally, ignored by Git, and is not part of
the public repository.

## Readiness stages (never merge them)

- **Stage A — Local Add-on Ready**: local implementation, tests, isolated stand
  checks, local package (`origin: local-build`), documentation. rustypad 0.1.0
  passed this stage.
- **Stage B — Release Ready**: public GitHub repository exists, public CI has
  passed, and the official package was built by `.github/workflows/release.yml`
  from a `vX.Y.Z` tag and attached to that tag's GitHub Release by
  `github-actions[bot]` with real SHA-256/size metadata. **Done for 0.1.0
  (2026-12-27):** clean-history public repo `thebefast6239/rustypad`
  (`main` = tag `v0.1.0` = `31ceda6` at release time; local `main` later 4
  commits ahead at `d674dd6`, plus uncommitted 0.2.0 work, not pushed), CI run
  `52125419364` success, Release
  run `52125424062` both jobs success, release `v0.1.0` published with 4 assets
  (ZIP 6,528,740 bytes, SHA-256
  `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`).
- **Stage C — Submission Ready**: install/Open/live look/Remove verified from
  the public HTTPS release, final catalog entry/patch generated from real CI
  metadata, upstream `cargo test -p rf-app --lib addons_page --locked` passed
  with the final entry (13 passed at `f93bce69` and `c34d2e7c`; earlier 13/13
  at `fc08c41`), PR text prepared. **Complete / accepted for 0.1.0:** PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) was merged by
  maintainer `gelenmedya` on 2026-12-27T21:05:44Z (merge commit
  `c4f5c9542496a844658bcefc757f35142ab2d3de`; only `addons.json`, +27/-0), and
  `rustypad` 0.1.0 is listed in upstream `addons.json` as a community add-on
  marked **experimental** (24th of 25 entries at verified `main` `b7be8850`,
  last `dockplay`). Maintainer commit `471d0a4c` reformatted only whitespace
  and apostrophe escaping; parsed JSON is identical. `docs/ADDON_SUBMISSION.md`
  is kept as the historical 0.1.0 record. Version-to-version update from a
  second public release is still untested (only a local same-bytes simulation
  exists). 0.2.0 is in progress in the uncommitted working tree (2026-12-28):
  COM `IFileOpenDialog`/`IFileSaveDialog` dialogs and symlink-aware/`ReplaceFileW`
  save safety are implemented and locally tested (full `check.bat` passed;
  128 tests; 8 file-symlink tests skipped on the non-admin machine with error
  1314; reviewer APPROVE, no BLOCKER/HIGH/MEDIUM); the version is still 0.1.0
  and no 0.2.0 release, tag or catalog update exists yet.

Local builds and local simulations never count as official CI provenance.

## Principles

- The official catalog package is built by the repository's public GitHub
  Actions workflow from a `vX.Y.Z` tag and attached to that tag's GitHub Release
  by `github-actions[bot]`; it is never uploaded by hand.
- Only the owner pushes `main` and tags. Pushing `main` runs CI but never
  publishes a release. Pushing a `vX.Y.Z` tag triggers
  `.github/workflows/release.yml`.
- `scripts/package.ps1` uses the same staging layout for local testing, but its
  output is explicitly `origin: local-build` in `dist\package-manifest.json` and
  must not be used in `addons.json`.
- `scripts/prepare-addon-entry.ps1` accepts only a public GitHub Release whose
  author and asset uploader are `github-actions[bot]`, whose metadata says
  `origin: github-actions`, and whose downloaded ZIP matches the CI metadata,
  `.sha256` asset, size and structure.
- Binaries are **not code-signed**; do not claim code signing anywhere.

## Vetted GitHub Actions (verified 2026-12-27)

The workflows use only these four official GitHub actions pinned to commit
SHAs (verified against the GitHub API and each action's `action.yml` on
2026-12-27). No third-party actions and no repository secrets are used; the
only credential is the scoped `github.token` (plus the runner's runtime
artifact token used by `actions/download-artifact` for an artifact from the
same workflow run).

| Action | Tag | Commit SHA |
| --- | --- | --- |
| `actions/checkout` | v4.2.2 | `11bd71901bbe5b1630ceea73d27597364c9af683` |
| `actions/cache` | v4.2.3 | `5a3ec84eff668545956fd18022155c47e93e2684` |
| `actions/upload-artifact` | v7.0.2 | `cf430e030ddbb5b0abf93d22962f4752f3646cd9` |
| `actions/download-artifact` | v8.0.2 | `9000827ccba6bdab643e8b6fd33ac0654aef8333` |

`upload-artifact` v7.0.2 and `download-artifact` v8.0.2 are the node24 lines.
Changing a pin requires a separate reviewed change that re-verifies the SHA,
the action's inputs used here and its runtime; do not float to `@v4`/`@v7`
tags.

## Versioning and repository checks

- Version lives in `Cargo.toml` (`version = "0.1.0"`); workspace/lock files are
  committed. Tag is `v` + version (`v0.1.0`).
- `release.yml` fails if the ref is not a tag, the tag is not `vX.Y.Z`, the
  `Cargo.toml` package name is not `rustypad`, the tag does not equal
  `v<version>`, or the checked-out `HEAD` differs from `GITHUB_SHA`.
- The tagged commit must be on `main`: the workflow asks the GitHub compare API
  for `GITHUB_SHA...main` and accepts only `ahead` (the commit is an ancestor
  of `main`) or `identical`; `behind`, `diverged` or an API error fails the
  run. It also asks `repos/<repo>/commits/<tag>` and requires the remote tag to
  resolve to `GITHUB_SHA`.
- `Cargo.lock` is checked by every `--locked` command and again after the
  package build: it must be tracked (`git ls-files --error-unmatch`),
  `git diff --exit-code HEAD -- Cargo.lock` must pass, `git status --porcelain
  --untracked-files=all -- Cargo.lock` must be empty, and its SHA-256 must equal
  the `CARGO_LOCK_SHA256` recorded before the build.
- rustypad has no self-updater; RustyFiles updates installed add-ons from the
  catalog entry's pinned version/URL/SHA-256/size.

## Workflow `.github/workflows/ci.yml`

- Trigger: `push` to `main` and `pull_request`. Top-level `permissions:
  contents: read`; concurrency cancels superseded runs; never publishes.
- Checkout uses `persist-credentials: false`.
- Installs pinned Rust 1.100.0 with rustfmt/clippy; caches Cargo registry, git,
  `target` and `~/.cargo-audit` with key suffix `audit-0.23.0` (restore keys
  stay broad; the version check below fixes any stale cached binary).
- Installs and verifies **pinned `cargo-audit` 0.23.0** (see "cargo-audit
  pin" below), then runs `cargo fmt --all -- --check`, `cargo check
  --all-targets --locked`, `cargo clippy --all-targets --locked -- -D
  warnings`, `cargo test --locked`, `cargo build --release --locked`,
  `cargo audit`.

## Workflow `.github/workflows/release.yml`

Trigger: `push` tags `v*.*.*` only. Top-level `permissions: contents: read`;
concurrency group `release-${{ github.ref_name }}` with
`cancel-in-progress: false`. The workflow has two jobs so that no job which
can write to the repository also runs repository code or holds persisted
checkout credentials.

### Job `build` (`permissions: contents: read`, `windows-latest`)

1. `actions/checkout` v4.2.2 with `persist-credentials: false` (the token is not
   stored in `.git/config`).
2. Install pinned Rust 1.100.0 with rustfmt/clippy/x86_64-pc-windows-msvc.
3. Restore cache for Cargo registry/git, `target` and `~/.cargo-audit`; key
   `...-release-x64-<Cargo.lock,rust-toolchain.toml hash>-audit-0.23.0`.
4. **Install and verify pinned `cargo-audit` 0.23.0** into `~/.cargo-audit`:
   if the cached binary exists, `cargo-audit.exe --version` must print exactly
   `cargo-audit 0.23.0`; otherwise the stale directory is removed,
   `cargo install cargo-audit --locked --version 0.23.0 --root ...` runs (exit
   code checked), the direct binary version check is repeated and the step
   fails unless it matches. The `bin` directory is appended to `GITHUB_PATH`.
5. Validate tag, version, commit, `Cargo.lock` and `main` relationship (this
   step alone gets `env: GH_TOKEN: ${{ github.token }}`; it has `contents:
   read` through the job):
   - tag regex `^v\d+\.\d+\.\d+$`, `GITHUB_REF_TYPE == tag`,
     `GITHUB_REF == refs/tags/<tag>`; tag values come from environment
     variables and are validated before they are used in API paths — no
     `${{ github.ref_name }}` expression is interpolated into scripts;
   - `Cargo.toml` package `rustypad`, version `X.Y.Z`, tag == `v<version>`;
   - `git rev-parse HEAD == GITHUB_SHA`;
   - `Cargo.lock` tracked; its SHA-256 is recorded as `CARGO_LOCK_SHA256`;
   - remote tag resolves to `GITHUB_SHA` via
     `gh api repos/<repo>/commits/<tag> --jq .sha`;
   - compare API `repos/<repo>/compare/<sha>...main` status is `ahead` or
     `identical` (fail on `behind`, `diverged` or API error);
   - writes `VERSION`, `RELEASE_RUN_URL` and `CARGO_LOCK_SHA256` to
     `GITHUB_ENV`.
6. `cargo fmt --all -- --check`, `cargo check --all-targets --locked`,
   `cargo clippy --all-targets --locked -- -D warnings`, `cargo test
   --locked`, `cargo audit` (the pinned binary is on `PATH` for later steps).
7. Run `scripts/package.ps1` with `RUSTYPAD_NO_PAUSE=1`: builds the release
   exe, stages `rustypad.exe` + README/LICENSE/THIRD_PARTY_NOTICES at ZIP root,
   verifies ZIP entry list (no nested folders, no source/debug files, MZ
   header), computes SHA-256 and exact size, copies `rustypad-256.png`,
   writes `package-manifest.json` (`origin: local-build`).
8. Verify `Cargo.lock` unchanged (tracked, `git diff --exit-code HEAD`,
   `git status --porcelain --untracked-files=all` empty, SHA-256 equals the
   recorded `CARGO_LOCK_SHA256`).
9. Create CI release metadata, release notes and a clean release bundle
   `dist/release-bundle` containing **exactly five files**:
   - `rustypad-<version>-x64.zip`
   - `rustypad-<version>-x64.zip.sha256`
   - `rustypad-256.png`
   - `release-metadata.json`
   - `release-notes.md`

   The step re-verifies the package hash/size against `package-manifest.json`,
   the `.sha256` line against the ZIP, the ZIP root entries (exactly
   `LICENSE`, `README.md`, `THIRD_PARTY_NOTICES.md`, `rustypad.exe`, no nested
   paths, MZ header) and the 256×256 icon. It writes `release-metadata.json`
   with `schema: 1`, `origin: github-actions`, `repository`, `tag`, `version`,
   `commit`, `run_url`, `built_at`, `package_id: rustypad`,
   `executable: rustypad.exe`, `architecture: x64`,
   `target: x86_64-pc-windows-msvc`, `package_file`, `size`, `sha256`,
   `icon_file: rustypad-256.png`, then checks that the bundle contains only
   the five files and that the copied ZIP/hash file match the verified package.
10. Upload the bundle with `actions/upload-artifact` v7.0.2 as
    `rustypad-release-bundle` (`path: dist/release-bundle`,
    `if-no-files-found: error`).

### Job `publish` (`needs: build`, `permissions: contents: write` only, `windows-latest`)

No checkout and no `actions: read`: the job only downloads its own run's
artifact (through the runner's runtime artifact token), verifies the files
locally and talks to the GitHub Releases API with step-scoped `GH_TOKEN`.

1. `actions/download-artifact` v8.0.2: download `rustypad-release-bundle` into
   `release-bundle`.
2. **Verify downloaded bundle locally** — this step has no `GH_TOKEN` and only
   reads files:
   - tag regex `^v(\d+\.\d+\.\d+)$`, tag ref, repository and commit format;
     version is derived from the tag, not from the bundle itself;
   - `release-bundle` contains exactly the five expected file names and no
     directories;
   - `release-metadata.json` parses and matches: `schema == 1`,
     `origin == github-actions`, `repository == GITHUB_REPOSITORY`,
     `tag == GITHUB_REF_NAME`, `version`, `commit == GITHUB_SHA`,
     `run_url == <server>/<repo>/actions/runs/<run_id>`,
     `package_id == rustypad`, `executable == rustypad.exe`,
     `architecture == x64`, `target == x86_64-pc-windows-msvc`,
     `package_file`, `icon_file == rustypad-256.png`, `size > 0`,
     `sha256` is 64 lowercase hex characters, `built_at` has the expected UTC
     format;
   - ZIP length and SHA-256 equal the metadata; the `.sha256` file names the
     same ZIP and hash;
   - ZIP root entries are exactly `LICENSE`, `README.md`,
     `THIRD_PARTY_NOTICES.md`, `rustypad.exe`, with no nested paths and the
     `rustypad.exe` entry starts with the MZ header;
   - `rustypad-256.png` is 256×256; `release-notes.md` is not empty.

   Downloaded files and repository code are never executed.
3. **Create, verify and publish the release idempotently** (step-only
   `env: GH_TOKEN: ${{ github.token }}`):
   - recompute SHA-256 and size of the four release assets from the bundle and
     revalidate the tag regex;
   - verify the remote tag resolves to `GITHUB_SHA` (`gh api
     repos/<repo>/commits/<tag> --jq .sha`);
   - discover an existing release for the tag through GraphQL
     `repository(owner,name){release(tagName){databaseId isDraft}}`
     (REST `/releases/tags/<tag>` does not return drafts) and then fetch the
     release by id from REST `repos/<repo>/releases/<id>`;
   - **existing published release**: it must be authored by
     `github-actions[bot]`, have the same `tag_name`, `prerelease == false` and
     a non-empty `published_at`. It must contain exactly the four expected
     asset names; for each asset `state == uploaded`, uploader
     `github-actions[bot]`, size equal to the local bundle, digest equal to
     `sha256:<local sha256>` (if the API returns no digest, the exact asset is
     downloaded through the authenticated assets API and hashed instead), and
     `browser_download_url` equal to
     `https://github.com/<repo>/releases/download/<tag>/<name>`. When everything
     matches, the step prints the release URL and exits successfully **without
     any mutation**. Any mismatch or a release created by someone else fails
     the step without modifying the release;
   - **existing draft**: it must be authored by `github-actions[bot]` and have
     the same `tag_name` (otherwise fail without touching it). It is deleted by
     release id with `gh api -X DELETE repos/<repo>/releases/<id>` — this
     deletes only the draft release object, never the Git tag
     (`--cleanup-tag` is never used) — and then recreated;
   - **create draft**: `gh release create <tag> --repo <repo> --verify-tag
     --draft --title "rustypad <version>" --notes-file
     <bundle>/release-notes.md <4 asset paths>`;
   - **verify the draft before publishing**: rediscover it via GraphQL + REST
     and require `draft == true`, author `github-actions[bot]`, same tag,
     exactly four assets with the expected names, `state == uploaded`,
     uploader `github-actions[bot]`, size and digest (or download-and-hash
     fallback). Draft assets use draft/untagged download URLs, so the final
     public tag `browser_download_url` is verified only after publishing;
   - **publish**: `gh release edit <tag> --repo <repo> --draft=false`, then
     fetch `repos/<repo>/releases/tags/<tag>` and verify `draft == false`,
     `prerelease == false`, author `github-actions[bot]`, tag, non-empty
     `published_at`, the four assets again (name, size, digest/uploader,
     uploader, URL) and `html_url ==
     https://github.com/<repo>/releases/tag/<tag>`; print `html_url`.

The release has four release assets: `rustypad-<version>-x64.zip`,
`rustypad-<version>-x64.zip.sha256`, `rustypad-256.png` and
`release-metadata.json`. `release-notes.md` travels only inside the workflow
artifact and becomes the release body.

### Reruns, idempotency and failures

- Any failure stops the job. Failures before the package step leave no release;
  a failure after the draft was created leaves a draft owned by
  `github-actions[bot]`, which the next run replaces by id.
- **Full workflow rerun after a release is published fails closed.** "Re-run
  all jobs" rebuilds the ZIP from the same tag; ZIP bytes/timestamps differ,
  so the new SHA-256/size cannot match the already published release. The
  publish job detects the mismatch, reports it and does not modify the
  release. This is expected: do not delete the published release to "fix" a
  full rerun.
- **Publish-only rerun with the original artifact is a no-op.** Choosing
  "Re-run failed jobs" or re-running only the `publish` job downloads the same
  artifact from the original run, verifies it, finds the published release
  matching it exactly and exits successfully without changing anything.
- If the original run's artifact is no longer available (artifact retention
  expired), a publish-only rerun cannot download it; do not replace the
  published release with a rebuilt artifact.
- A release created by someone other than `github-actions[bot]`, a prerelease,
  an unexpected asset set or any digest/size/uploader/URL mismatch fails the
  job without mutation.
- Tags and published releases are never deleted by the workflow. Agents never
  run release, tag or push operations; the owner alone performs external
  publication actions.

## cargo-audit pin (CI and local owner scripts)

- Version **0.23.0** is pinned everywhere. The direct binary
  `cargo-audit.exe --version` prints `cargo-audit 0.23.0`; through Cargo,
  `cargo audit --version` prints `cargo-audit-audit 0.23.0`, so all scripts
  check the binary itself.
- CI (`ci.yml` and the `release.yml` build job) installs
  `cargo install cargo-audit --locked --version 0.23.0 --root ~/.cargo-audit`
  when the cached binary is missing or does not report exactly
  `cargo-audit 0.23.0`, and fails if the version is still wrong. Cache keys
  end in `audit-0.23.0`; restore keys stay broad so other caches can still be
  reused, and the version check reinstalls a stale binary.
- Local owner scripts: `scripts/common.ps1` defines
  `$RequiredCargoAuditVersion = '0.23.0'`, `Find-CargoAudit` prefers
  `%USERPROFILE%\.cargo\bin\cargo-audit.exe` and then `PATH`, and
  `Get-CargoAuditVersion` runs the binary's `--version` and returns only a
  `cargo-audit <version>` answer. `scripts/setup.ps1` compares the installed
  version and runs `cargo install cargo-audit --locked --version 0.23.0
  --force` when it is missing, different or undetermined, then re-checks.
  `scripts/check.ps1` runs `cargo audit` only with version 0.23.0 and marks the
  check failed (telling the owner to run `setup.bat`) otherwise.
- Current audit result (2026-12-27): exit 0, no known vulnerabilities, two
  allowed warnings for unmaintained transitive crates `paste 1.0.15`
  (RUSTSEC-2024-0436) and `ttf-parser 0.25.1` (RUSTSEC-2026-0192) with no fixed
  versions. Bumping the pin is a separate reviewed change.

### Verification status

Verified live on the clean-history public repository on 2026-12-27 (only refs
`main` + `v0.1.0`; 3 commits; no owner guides anywhere in history):

- **CI run `52125419364`** (push `main`, `31ceda6`): **success**
  (14:49:36–15:15:27Z, job "Format, lint, test, build, audit (Windows x64)"),
  <https://github.com/thebefast6239/rustypad/actions/runs/52125419364>.
- **Release run `52125424062`** (tag `v0.1.0`, `31ceda6`): **success**.
  `build` job "Test, package and create release bundle (read-only)"
  (14:49:40–15:06:09Z) success; `publish` job "Publish verified release bundle
  (contents: write only)" (15:06:11–15:06:23Z) success —
  <https://github.com/thebefast6239/rustypad/actions/runs/52125424062>.
- **Release `v0.1.0`** (id `499676540`):
  <https://github.com/thebefast6239/rustypad/releases/tag/v0.1.0> — published
  2026-12-27T15:06:22Z, draft false, prerelease false, author
  `github-actions[bot]`, target `main`, exactly 4 assets all uploaded by
  `github-actions[bot]`:
  - `rustypad-0.1.0-x64.zip` — 6,528,740 bytes, SHA-256
    `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`
  - `rustypad-0.1.0-x64.zip.sha256` — 89 bytes, digest
    `sha256:ea2c36442ff9f72de3b78fff52623143299021a3ac83ea0b35a8a71e15ed7dc5`
  - `rustypad-256.png` — 6,969 bytes, digest
    `sha256:592ba3a772047816f588a735c3393d3710d2aa083f33456eac89ea5693a0b7a2`
  - `release-metadata.json` — 626 bytes, digest
    `sha256:21c04b0ab8b97820a9a8575441b080d7d55ea464e1a73d2b3cbbb4e07d0340f5`

The `publish` draft-URL check bug found on the earlier pre-clean run was fixed
in `3d5cb91` and **confirmed live** on this clean-history run: the draft is
verified without public tag URLs, public download URLs are verified only after
publishing, and the four assets were re-verified as `github-actions[bot]`.
Old pre-clean runs (`52118822362`/`52118855807`) are historical only, not
provenance. Local mocked-`gh` scenarios, YAML/AST checks and the temp-dir
bundle run remain valid local evidence, not a replacement for this run. The
real-process recovery check (`test-recovery-e2e.bat`) passed 8/8 locally on
2026-12-27 (see its section below). Post-release commits after `31ceda6`
(script fixes `0635357`, `073a5c4`, docs `2f50c1d`, `d674dd6` and the
uncommitted 0.2.0 working tree) are on local `main` (at the 0.1.0 release 3
commits ahead of `origin`; now `d674dd6`, 4 ahead, not pushed) and are **not**
in the published 0.1.0 archive.

## Preparing the catalog entry (from the public release)

Run:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\prepare-addon-entry.ps1
```

The script (fixed in `0635357`, CRLF-safe for Windows PowerShell 5.1 +
`core.autocrlf=true`: passes `git -c core.autocrlf=false`, temporarily relaxes
EAP around native git calls and checks `$LASTEXITCODE` explicitly; remote
`git remote get-url` hardened too; and in `073a5c4`, single backslashes in the
generated `description`/`usage` paths) resolves the repository from
`-Repository owner/repo` or `git remote get-url origin`, computes the tag from
`Cargo.toml`, queries the public GitHub Releases API, and verifies:

- release is published (not draft/prerelease), `tag_name == vX.Y.Z`, author
  login `github-actions[bot]`;
- assets exist with expected names and `browser_download_url` exactly
  `https://github.com/<repo>/releases/download/v<version>/<asset>`;
- each asset uploader login is `github-actions[bot]`;
- `release-metadata.json` has `origin: github-actions`, matching repository, tag,
  version, package_file, 40-hex commit, run_url and 64-hex sha256, size > 0;
- downloaded ZIP size equals metadata size and GitHub asset size; computed
  SHA-256 equals metadata and `.sha256` asset; the ZIP contains **exactly the
  four expected root names** (`LICENSE`, `README.md`, `THIRD_PARTY_NOTICES.md`,
  `rustypad.exe`) — no nested, extra, missing or personal files — and
  `rustypad.exe` starts with the MZ signature; `rustypad-256.png` is 256×256;
- `addons-entry.json` is generated with those verified values, source repository,
  owner as author, English summary/description/usage, release icon URL and raw
  tag screenshot URLs;
- upstream `addons.json` is fetched, the entry is appended at the end, existing
  entries are verified unchanged, and a minimal unified patch (`dist\addons.patch`)
  with only added lines is written along with `dist\addons.json.new` (this
  append-only behavior was correct for the first 0.1.0 entry; it must be
  extended with a replace-existing-entry mode before the next update).

If any check fails, the script exits with an error and writes no catalog entry;
never substitute local built hashes or fake URLs.

**Real result for `v0.1.0` (2026-12-27, final regenerated artifacts with fixes
`0635357` + `073a5c4`):** plain invocation exit 0 against
<https://github.com/thebefast6239/rustypad/releases/tag/v0.1.0>, generating
deterministic local/gitignored artifacts (not committed):
`dist\addons-entry.json` 2,699 B (SHA-256
`f13bddbcd1a7f473571539ddb33a8fff1da22211994b07f89765ae621a183e1f`; parsed
`description`/`usage` use single backslashes `%APPDATA%\rustypad`,
`%LOCALAPPDATA%\rustypad`, `%APPDATA%\rustypad\settings.json`; raw JSON normal
`\\` escapes), `dist\addons.patch` 3,165 B (SHA-256
`ac9c4f8ae346d64496a8d245d79a4e0f60683547397e89df5bee605d5c9ac235`; 38 lines,
hunk `@@ -789,6 +789,33 @@`, 27 added data lines, 0 removed) and
`dist\addons.json.new` 90,073 B (SHA-256
`b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06`; 24 entries:
23 upstream unchanged + `rustypad` appended last). Upstream `main` advanced
during catalog verification: `addons.json` at `f93bce69` (unchanged at
`c34d2e7c`) is 87,291 B, SHA-256
`7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`, 23
entries, last `rusty-rdc` (new since the `fc08c41` audit: `mrpicker`,
`rusty-rdc`); the patch appends `rustypad` after `rusty-rdc`; `git apply
--check` + `git apply` in temp clones exit 0 at both commits and produce a file
byte-identical to `dist\addons.json.new`, with all old 23 entries unchanged.
That patch was merged as PR #7018 (2026-12-27T21:05:44Z; entry reformatted
only in `471d0a4c`); for the next version the script needs the replace-entry
mode described above.
The files in `docs/addons-entry.template.json` /
`docs/upstream-addons.patch.template` are kept only because `addon-check.ps1`
requires them; they are historical placeholders, not submittable (see
"Templates and files" below).
`addon-check.bat`'s Stage B/C section additionally expects
`dist\release-metadata.json` (the public release's metadata) and a
`dist\rustypad-0.1.0-x64.zip`/`.sha256` matching the CI hash/size; copying the
public release assets into gitignored `dist\` makes that optional local report
show PASS (the local-build ZIP differs and remains local only).

PR #7018 carried this generated entry and was merged by `gelenmedya` on
2026-12-27T21:05:44Z (merge commit `c4f5c954`); rustypad 0.1.0 is listed as
experimental (24th of 25 entries at verified `main` `b7be8850`, last
`dockplay`). Maintainer commit `471d0a4c` reformatted the entry's whitespace and
apostrophes only (semantic JSON identical).

## Updating the listed add-on for a new version (e.g. 0.2.0; not done yet)

Status (2026-12-28): the 0.2.0 dialog and save-safety changes are implemented
in the uncommitted working tree (base HEAD `d674dd6`). Full `check.bat`
(`RUSTYPAD_NO_PAUSE=1`) passed locally (128 tests, audit 0.23.0 exit 0; 8
file-symlink tests skipped locally with error 1314 — run on CI/symlink-capable
machine first); reviewer APPROVE (no BLOCKER/HIGH/MEDIUM). `Cargo.toml` is
still `0.1.0`; the steps below still have to be done, including the
`prepare-addon-entry.ps1` replace mode.

1. Bump the version in `Cargo.toml`, commit on `main` (owner pushes — agents
   never push), tag `vX.Y.Z`, and let the tag-triggered `release.yml` build and
   publish the new ZIP/assets as `github-actions[bot]` (never upload by hand;
   never full-rerun the workflow after publishing; keep `v0.1.0` immutable).
2. Run `scripts\prepare-addon-entry.ps1` against the new public release.
   **Current script limitation:** it **appends** a new `rustypad` entry and must
   first be updated with a replace-existing-entry mode; the catalog already
   contains `rustypad`, so appending would create a duplicate. Rerun against
   the current upstream `main` (it moves fast).
3. The PR must change only `addons.json` and **replace** the existing `rustypad`
   entry in place: new `version`, release URL, SHA-256 and size. Include a
   **new VirusTotal scan link** for the new ZIP in the PR (maintainer request;
   `docs/addons.md` requires source review + CI ZIP SHA-256 + VirusTotal scan
   before an update). Use the PR title style from `docs/addons.md` (example:
   "rustypad in the add-on list is 0.2.0").
4. Rerun `cargo test -p rf-app --lib addons_page --locked` (and
   `who_made_an_addon`) in a separate clone with the updated entry; check
   `git apply --check`/`git apply` in a temp clone.
5. Maintainer feedback for the next version: "change the version, link, SHA-256
   and size in the entry and put the new VirusTotal link in the pull request."
6. After the new release is public, verify a **real version-to-version update**
   from 0.1.0 in an isolated stand (`test-addon.bat` / lifecycle check) — still
   untested until then.

## Testing the public release

- Local isolated stand (local manifest, not the public release):
  `test-addon.bat` copies the installed RustyFiles into `dist\test-addon`,
  creates isolated configs, writes a local manifest pointing at the local ZIP,
  and launches with
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_ADDONS_MANIFEST`,
  `RUSTYFILES_MULTI_INSTANCE=1`, `RUSTYPAD_CONFIG_DIR`.
- Owner-guided lifecycle check (Remove and local Update simulation):
  `test-addon-lifecycle.bat` (see the next section). It is a **local isolated
  simulation** and does not replace the public HTTPS verification.
- Local real-process recovery check: `test-recovery-e2e.bat` drives the built
  `rustypad.exe` through Win32 window messages in an isolated temporary config
  (see "Local real-process recovery check" below). It is a local developer/QA
  check and is not part of `check.bat` or CI.
- Public HTTPS release: after `dist\addons-entry.json` exists run
  `scripts\test-addon.ps1 -SkipPackage -PublicEntry dist\addons-entry.json`.
  That uses the real release URL/SHA-256/size in the isolated test copy.
  **Verified 2026-12-27** against the published `v0.1.0` release (isolated copy
  of installed RustyFiles `1.3.5-nightly.20261225.g71619f2` under
  `dist\test-addon`, isolated configs, main RustyFiles untouched; ignored
  evidence `.agent/reports/addon-public-https-verification.md`):
  - Install via real Settings → Add-ons card (Community · thebefast6239,
    Experimental, Windows): RustyFiles downloaded the ZIP from the public HTTPS
    release, checked SHA-256 against the entry and fetched the logo; installed
    exactly `rustypad.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`;
    `installed.json` `{"version":"0.1.0","exe":"rustypad.exe"}`; card showed
    "Installed 0.1.0", 4 screenshots loaded, "v0.1.0 MIT 6.5 MB".
  - Open: launched with `--theme system --lang system` and `RUSTYFILES_LOOK`;
    dark look.json (theme dark, material mica, accent `#4CC2FF`), English UI;
    typed `Public HTTPS release check: unsaved text ✓` via WM_CHAR → title
    `*Untitled - rustypad`, status Modified, recovery snapshot written (UTF-8 ✓
    preserved).
  - Live look: isolated `addons\look.json` changed dark/mica → light/solid →
    dark/mica; running rustypad switched live within ~1 s each time, preserving
    unsaved text.
  - Remove while rustypad had unsaved text: RustyFiles waited/terminated
    rustypad (window gone ~5 s), UI returned to `Install`, recovery snapshot
    preserved outside the add-on folder. Upstream nuance observed: two
    runtime-locked files (`rustypad.exe`, `THIRD_PARTY_NOTICES.md`) remained in
    the add-on folder on disk after remove because the process was exiting; not
    a data-safety issue.
  - Standalone relaunch with isolated `RUSTYPAD_CONFIG_DIR`: "Unsaved text
    recovered" dialog; Enter/Restore restored the exact text as a new modified
    untitled document; handoff wrote the new-PID snapshot then removed the old
    source snapshot (single record).
  - **Not tested:** a real version-to-version update through a second public
    release (only the earlier local same-bytes 0.1.0→0.1.1 manifest simulation);
    the full interactive `test-addon-lifecycle.bat` remains owner-manual.
- Catalog test: in a separate clone of RustyFiles with the final entry applied
  to `addons.json`, run `cargo test -p rf-app --lib addons_page`. **Verified
  2026-12-27 before the merge with the FINAL regenerated artifacts** at
  upstream `f93bce69c831abe3babf22aa9fc613f9701aeb69` and
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c` (temp shallow clones,
  `dist\addons.patch` applied: only `addons.json` changed, bytes =
  `dist\addons.json.new`; 23 existing entries unchanged, 24 total): `cargo test
  -p rf-app --lib addons_page --locked` exit 0 at both — **13 passed, 0 failed,
  0 ignored** (2889 filtered out at `f93bce69`, compile 10m45s; 2892 at
  `c34d2e7c`); supplementary `cargo test -p rf-app --lib who_made_an_addon
  --locked` 1 passed at both; warnings were pre-existing upstream only; temp
  clones deleted. Earlier at `fc08c41` with the previous wording revision:
  13/13 (2879 filtered out; historical). These tests are generic catalog/list/
  search/logo/locale checks and do not assert rustypad-specific URL/SHA-256/
  size. PR #7018 was merged 2026-12-27T21:05:44Z; for the next update rerun
  these tests with the updated entry before opening the PR.

## Local lifecycle check (`test-addon-lifecycle.bat`)

`scripts\test-addon-lifecycle.ps1` (run through the root
`test-addon-lifecycle.bat`, double-click friendly, Windows PowerShell 5.1
compatible) is a semi-automated verifier for the Remove and Update scenarios.
It works **only** inside `dist\test-addon`: it copies the installed RustyFiles
into an isolated stand with its own `rustyfiles-config`, `rustypad-config`,
manifest and environment variables, and never touches the main RustyFiles
installation/settings or the real rustypad settings. It stops only processes
whose path lies under `dist\test-addon`.

Usage:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\test-addon-lifecycle.ps1
```

Options: `-SkipPackage` (reuse `dist\rustypad-<version>-x64.zip`),
`-SkipRecoveryCheck`, `-TimeoutSeconds 120` (wait limit per step; the script
polls and prints a reminder every 20 seconds), `-RustyFilesExe <path>` (or the
`RUSTYFILES_EXE` environment variable). `RUSTYPAD_NO_PAUSE=1` skips only the
final "press Enter" pause; the script still waits for the owner's clicks in
the isolated RustyFiles window.

Phases:

1. **Preparation**: builds the local package with `package.ps1` unless
   `-SkipPackage`; verifies the local ZIP hash/size; copies RustyFiles to
   `dist\test-addon\rustyfiles-copy`; writes the single local manifest
   `dist\test-addon\addons.json` (the only test manifest file; there is no
   second manifest) with the `Cargo.toml` version (0.1.0); makes a
   byte-identical copy named `rustypad-0.1.1-x64.zip` in
   `dist\test-addon\lifecycle\`, clearly labelled as a **local update
   simulation** (Phase 5 rewrites the same manifest file to version `0.1.1`
   pointing at that copy with the same hash/size); extracts `rustypad.exe`
   from the local ZIP into `dist\test-addon\lifecycle\standalone\` for the
   standalone recovery check.
2. **Install, Open and unsaved text**: launches the isolated RustyFiles copy and
   polls for `installed.json` under the isolated `addons\rustypad`, the
   executable `addons\rustypad\<version>\rustypad.exe`, `addons\look.json`
   (valid JSON), a rustypad process whose path is that executable, a recovery
   snapshot `recovery-<pid>-<stamp>.json` in the isolated
   `rustypad-config\recovery` (valid layout version 1, matching pid, non-empty
   `text`; the text itself is never printed) and that settings/recovery live
   outside the add-on folder.
3. **Remove with unsaved text**: asks the owner to click Remove while rustypad
   shows typed unsaved text; polls until `addons\rustypad` is gone, checks that
   processes from that folder exited (30 s), that `addons\look.json` remains,
   and that the isolated recovery snapshot and `settings.json` state (absent =
   default, or valid JSON) are preserved.
4. **Standalone recovery (optional, `-SkipRecoveryCheck` skips it)**: starts the
   extracted `rustypad.exe` with only the isolated `RUSTYPAD_CONFIG_DIR`
   (`RUSTYFILES_LOOK` and RustyFiles variables removed), asks the owner to
   press Restore, and verifies the new snapshot for the standalone process has
   the same text as the snapshot saved before Remove and that the original
   snapshot was removed; then stops only that stand process. Its new snapshot
   (for the restored modified untitled document) is kept in the isolated
   recovery folder on purpose, so later checks can prove it survives the
   update.
5. **Local Update simulation**: reinstalls `0.1.0` from the local manifest,
   opens it, records the recovery snapshot for the new process, switches the
   isolated manifest (the same `dist\test-addon\addons.json` file) to the
   `0.1.1` copy and asks the owner to Refresh and Update.
   **Recovery-dialog caveat:** because Phase 4 left its standalone snapshot in
   the isolated recovery folder, opening `0.1.0` again (Step B) shows the
   "Unsaved text recovered" dialog for that older snapshot. The script prints
   a prominent warning before Step A and in Step B: press **Not Now
   (Escape)** — do **not** press Restore (Enter) or Discard, because either
   consumes/deletes the kept snapshot and makes the "other recovery snapshots
   preserved" check fail (the failure message explains this and asks to rerun
   the scenario). The same "Not Now (Escape)" reminder is printed for the
   optional Open of `0.1.1` in Step E.
   Checks: `installed.json` version `0.1.1`,
   `addons\rustypad\0.1.1\rustypad.exe` byte-identical to the `0.1.0`
   executable from the local package, the old `0.1.0` folder removed when no
   old process is running (otherwise a note that a running old instance may
   keep its folder until its window is closed, which is upstream RustyFiles
   behaviour), `look.json` intact, the recorded recovery snapshot and settings
   preserved, and optionally that Open launches `0.1.1` from its own folder.
6. **Cleanup and summary**: stops only processes under `dist\test-addon`,
   prints PASS/FAIL/NOTE results, writes `dist\test-addon\lifecycle-report.json`
   (`origin: local-simulation`, summary counts and every check; document text
   is never included) and exits non-zero if any check failed.

The `0.1.1` update is the same bytes as the local `0.1.0` package under a
newer version label; it tests RustyFiles' update mechanism and rustypad's data
preservation locally, not a real release-to-release upgrade. The public HTTPS
install/Open/live look/Remove + recovery check was verified on 2026-12-27 (see
"Testing the public release" above); a real version-to-version update through a
second public release is still untested, and this full interactive owner-click
flow has not been run end to end yet. The 0.2.0 release (in progress in the
uncommitted working tree; not released yet) is the planned first real
version-to-version update test.

## Local real-process recovery check (`test-recovery-e2e.bat`)

`scripts\test-recovery-e2e.ps1` (run through the root `test-recovery-e2e.bat`,
Windows PowerShell 5.1+ compatible, ASCII-only source) is an automated
end-to-end check of rustypad's local recovery behavior against a real
rustypad process. It drives the real window with Win32 `PostMessageW` window
messages (`WM_CHAR` text input and Enter/`VK_RETURN` for the recovery dialog's
Restore action), so it requires an interactive Windows desktop session. It is
**not** a substitute for manual GUI review (see the owner's local manual
checklist) and is not part of `check.bat` or CI.

Usage:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\test-recovery-e2e.ps1
```

- Default executable: `target\release\rustypad.exe`. If that default file is
  missing, the script first runs `cargo build --release --locked`; `-Exe <path>`
  tests another build (a missing explicit path fails without building).
  Rebuild the release executable after changing `src/` so the check exercises
  the current code. `RUSTYPAD_NO_PAUSE=1` skips the final pause.
- Isolation: every launched rustypad process gets `RUSTYPAD_CONFIG_DIR`
  pointing to a fresh `%TEMP%\rustypad-recovery-e2e-<guid>` folder (with
  `RUSTYFILES_LOOK` removed); the caller's environment is restored and the
  temp folder removed in `finally`. Real `%APPDATA%`/`%LOCALAPPDATA%` rustypad
  data is never touched. Only a synthetic marker string is typed; document
  text is never printed (results show lengths and booleans only). The script
  stops only the process IDs it started.
- Checks (each printed as PASS/FAIL; exit code 0 and final line
  `E2E_RECOVERY_OK` only if all pass):
  1. continuous typing for ~3.2 s with no 900 ms pause produces a
     `recovery-<pid>-<stamp>.json` snapshot during typing, belonging to the
     running process and with non-empty text;
  2. after a forced termination (`Stop-Process -Force`) the snapshot remains
     and still parses;
  3. relaunch and Enter (Restore) writes a new snapshot for the new process
     with identical text before removing the old source snapshot, leaving no
     `.json.tmp` files;
  4. killing that process immediately after Restore keeps the new snapshot
     readable with the same text;
  5. relaunching again and pressing Enter restores again and leaves exactly
     one snapshot belonging to the current process with the same text.
- Local result (2026-12-27): passed locally against
  `target\release\rustypad.exe` rebuilt with `cargo build --release --locked`
  (8 passed, 0 failed, `E2E_RECOVERY_OK`, no leftover processes or temp
  folders) when started through `cmd /c test-recovery-e2e.bat` (two runs) and
  directly with `powershell.exe -NoProfile -ExecutionPolicy Bypass -File
  scripts\test-recovery-e2e.ps1`. Snapshot change detection uses the .NET
  SHA-256 helper from `scripts\common.ps1` (`Get-Sha256Hex`), not the
  `Get-FileHash` module cmdlet, so the `.bat` path also works under Windows
  PowerShell 5.1 when the caller exported a PowerShell 7 `PSModulePath`; a
  hashing failure is reported as `hashError=...` in the failing check detail
  instead of appearing as `snapshot=none`. It has not run on GitHub Actions or
  another machine. It is timing-sensitive on a heavily loaded desktop: if an
  Enter/Restore check times out, rerun once; it is not part of CI.

## Templates and files

- `docs/addons-entry.template.json` — historical/illustrative placeholder entry
  (contains `<GITHUB_USERNAME>`, `<SHA256...>`, size 0); not submittable. Kept
  only because `addon-check.ps1` requires the file to exist.
- `docs/upstream-addons.patch.template` — historical/illustrative minimal patch
  inserting the template at the end of upstream `addons.json`; it applied to an
  older upstream state and **no longer applies cleanly to current upstream
  `main`**; not submittable.
- Real deliverables are generated by `scripts/prepare-addon-entry.ps1` into
  gitignored `dist\`: `dist\addons-entry.json`, `dist\addons.patch`,
  `dist\addons.json.new` (from the public release; local artifacts, not
  committed). See `docs/ADDON_SUBMISSION.md`.
- `dist/` is ignored by Git and must never be committed or uploaded manually as
  the official package.
