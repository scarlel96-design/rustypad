---
description: Safe smoke check of the rustypad agent team configuration, roles, permissions, skills and delegation
agent: orchestrator
---

The owner invoked `/team-check` with optional note:

$ARGUMENTS

This is a safe verification of the autonomous engineering system itself. Do
not modify production code, docs or configs; do not run external publication
or destructive commands; do not commit. You may update ignored local files in
`.agent/` to record the check.

1. Verify the installed runtime/config statically: read `opencode.jsonc`,
   `AGENTS.md`, `docs/AGENT_SYSTEM.md`, `.opencode/agents/*.md`,
   `.opencode/commands/*.md`, `.opencode/skills/*/SKILL.md`; check that
   `default_agent` is `orchestrator`, all ten roles exist with expected modes,
   subagents deny `subagent`, read-only roles deny `edit`, publication/destructive
   commands are policy-denied, and skills/commands are present. If available,
   run read-only discovery commands (`opencode debug agents`,
   `opencode debug config`, `opencode debug paths`) and report exact output.
2. Runtime delegation smoke test (read-only, small): actually invoke via the
   `subagent` tool:
   - `upstream-guardian`: verify the current RustyFiles `main` commit and
     whether `docs/addons.md`/`addons.json` changed relative to
     `docs/UPSTREAM_TRACKING.md` (network read-only);
   - `researcher`: verify one concrete existing API/dependency fact against
     local sources/Cargo.lock (e.g. the `rf-glass` pinned rev and used calls,
     or GPUI/gpui-component versions) and report exact sources;
   - `reviewer`: independently inspect a small critical area of current
     rustypad (data-safety/recovery or release workflow) read-only and report
     findings in severity format.
3. Wait for real results; verify their claims against files/command output;
   do not fabricate session IDs or reports. If Desktop requires a restart/new
   session for config and delegation is unavailable, state that honestly,
   complete static checks and give the owner the exact next step instead of
   faking a runtime test.
4. Save state and a compact report to `.agent/`. Report in Russian: what was
   verified statically vs at runtime, real delegation results, limitations of
   enforcement (permissions/policies are not a complete sandbox), and any
   blockers.
