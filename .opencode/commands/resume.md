---
description: Resume unfinished rustypad work from docs, Git and local agent state
agent: orchestrator
---

The owner invoked `/resume` with optional direction:

$ARGUMENTS

Follow `AGENTS.md` and `docs/AGENT_SYSTEM.md`. At start:
1. Read `AGENTS.md`, `docs/PROJECT_STATUS.md`, `docs/UPSTREAM_TRACKING.md` if
   relevant, `.agent/state.json` and `.agent/current-task.md`.
2. Check `git status --short`, `git log -5 --oneline`, `git rev-parse HEAD`
   and the current diff. Reconcile with the state file; Git and files are truth.
3. Do not redo completed work, do not discard uncommitted changes, and do not
   assume old child sessions are still running (restart a fresh specialist
   with sufficient context if needed).
4. Continue the unfinished task in the recorded state (or the owner's new
   direction if provided); run remaining gates, review, docs and local commit
   as appropriate. Never push/publish.

Report in Russian: what state was recovered, what is being continued, checks/
results, and next action. Ask the owner only for genuine product decisions,
authorization, data-loss risk, irreversible/external actions or real blockers.
