---
description: Report current rustypad project and active task status without changing production code
agent: orchestrator
---

The owner invoked `/status` with optional focus:

$ARGUMENTS

Report only; do not modify production code, configs or docs and do not commit.
Read `AGENTS.md`, `docs/PROJECT_STATUS.md`, `docs/UPSTREAM_TRACKING.md`,
`.agent/state.json`, `.agent/current-task.md`, then actually check
`git status --short`, `git log -5 --oneline`, `git rev-parse HEAD` and the
current diff summary. Treat Git/files as truth over the state file.

Report in Russian in a compact version of the standard format:
- current readiness stage (Local Add-on Ready / Release Ready / Submission
  Ready) and what is verified vs awaiting owner/publication;
- active task (if any), phase, who is working, blockers;
- working tree state and last local commits;
- concrete next action for the owner or team.

If the state file and Git disagree, say so and reconcile. Never claim checks
ran unless the evidence is present.
