---
description: Fresh RustyFiles upstream check and compatible adaptation (no push)
agent: orchestrator
---

The owner invoked `/sync-upstream` with optional focus:

$ARGUMENTS

A fresh upstream check is mandatory for this command. Follow `AGENTS.md`,
`docs/UPSTREAM_TRACKING.md` and `docs/AGENT_SYSTEM.md`.

1. `upstream-guardian` checks the actual latest `gelenmedya/rustyfiles` `main`
   commit, latest public release and relevant files (`docs/addons.md`,
   `addons.json`, add-on look/store/launcher code, `crates/rf-glass`,
   workspace pins, `rf-gpui`, themes/fonts/scaling/CLI/material direction)
   against the last verified state in `docs/UPSTREAM_TRACKING.md`. If the
   network is unavailable, record that and do not advance the check date.
2. `researcher` verifies dependency/API details only where an actual change
   affects used APIs (no blind upgrades).
3. Assess compatibility impact; implement only necessary compatible fixes in
   bounded scope with tests (one writer at a time). Do not update dependencies
   blindly; do not change original RustyFiles.
4. `qa` runs relevant checks, `reviewer` reviews real diff if code/behavior
   changed, `docs` updates `UPSTREAM_TRACKING.md` and affected docs.
5. Fix until gates pass (max three attempts per cause); make local Conventional
   Commit(s) if green. Never push, tag, open PRs or contact maintainer.
Report in Russian with verified upstream commit/date, changes, impact, checks,
and any adaption proposed for a separate task.
