---
description: Prepare a local rustypad release without any external publication
agent: orchestrator
---

The owner invoked `/release` with optional focus:

$ARGUMENTS

Local release preparation only — **never** push, create tags on remotes, run
`gh release`, upload assets, publish crates, create repos or open PRs. Follow
`AGENTS.md`, `docs/RELEASE.md`, `docs/FIRST_RELEASE.md` and
`docs/AGENT_SYSTEM.md`.

1. Fresh upstream check through `upstream-guardian` is mandatory.
2. Inspect current version in `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`,
   `docs/PROJECT_STATUS.md` and readiness stage (Stage A vs B vs C). Do not
   bump the version or create a tag unless the owner explicitly asked.
3. Run `qa` checks (fmt/check/clippy/tests/build/release build/audit) and
   packaging checks (`package.bat`/`addon-check.bat` as appropriate; local
   artifacts remain `origin: local-build`, never official catalog assets).
   `reviewer` verifies release workflow and packaging diff/state.
4. `release` verifies CI/release workflow, pinned actions, provenance metadata,
   catalog entry/patch preparation requirements; `docs` updates affected release
   notes/status docs only if facts changed.
5. Fix blocking issues only if in scope for the release prep and safe; then
   re-run checks and review. Make local Conventional Commit(s) only if checks
   pass. Leave owner-only commands (`git push`, tag push, public release,
   `prepare-addon-entry.ps1`, PR) clearly listed for the owner.
Report in Russian with readiness status, verified facts, exact local commands
owner should run, and remaining public steps.
