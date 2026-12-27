---
description: Full RustyFiles add-on compatibility audit and adaptation (fresh upstream required)
agent: orchestrator
---

The owner invoked `/addon` with optional focus:

$ARGUMENTS

A fresh upstream check is mandatory. Follow `AGENTS.md`,
`docs/ADDON_COMPLIANCE.md`, `docs/INTEGRATION.md`, `docs/UPSTREAM_TRACKING.md`
and `docs/AGENT_SYSTEM.md`.

1. `upstream-guardian` performs a fresh check of `gelenmedya/rustyfiles`
   (`main` commit, `docs/addons.md`, current `addons.json`, add-on launch/look/
   install/update/remove source, `rf-glass`, `rf-gpui` direction) and records
   the verified commit/date/sources.
2. Audit rustypad compatibility: look.json v1 full contract/live sync, CLI
   (`--theme`, `--lang`, `--open`, `--`, unknown flags), Open/Install/Update/
   Remove lifecycle, package ZIP layout, no network/self-update/autostart,
   no `uninstall` argument (nothing changed outside own folder/settings),
   permissions/signing claims, entry/patch templates and release provenance.
3. If gaps need changes, implement only the compatible, necessary fixes with
   tests and review; otherwise leave working code untouched and report. Never
   change RustyFiles, bump dependencies blindly, or invent requirements.
4. `qa` runs relevant checks/tests; `reviewer` reviews actual code diff if any;
   `docs` updates `ADDON_COMPLIANCE`, `INTEGRATION`, `UPSTREAM_TRACKING` and
   `PROJECT_STATUS`. Public release/PR actions stay with the owner (never push/
   publish/open PR).
5. Local commit(s) only if checks pass. Report in Russian with compliance
   status, verified upstream, what changed, what remains blocked on the owner.
