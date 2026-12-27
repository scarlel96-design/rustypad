---
description: Read-only independent audit of the rustypad project and agent team
agent: orchestrator
---

The owner invoked `/audit` with optional focus:

$ARGUMENTS

This is a **read-only audit**: do not modify production code, configs, docs or
create commits. Follow `AGENTS.md` and `docs/AGENT_SYSTEM.md`.

- Inspect `git status`, `git log`, current HEAD/diff, docs status and
  `.agent/state.json`.
- Delegate in parallel where useful (max three children): `upstream-guardian`
  for a fresh upstream/requirements check if relevant, `researcher` for
  dependency/API/audit warnings, `reviewer` for data-safety/concurrency/
  recovery/release-workflow/security review of critical areas, `qa` for the
  executable baseline checks or test-coverage audit. Use the minimal sufficient
  team; read-only roles must not edit files.
- Verify claims against source and actual command output; record defects with
  severity and evidence. Do not fix anything automatically in this command; if
  a critical data-safety/security issue is found, report it separately and
  propose a focused next task.
- You may update `.agent/state.json`, `.agent/current-task.md` and
  `.agent/reports/` (ignored local state) to record the audit, but do not stage
  or commit them.
- Report in Russian: overall health, verified evidence, findings by severity,
  unverified areas, prioritized next tasks and a short owner checklist.
