---
description: Run the full engineering cycle for a new rustypad feature or enhancement
agent: orchestrator
---

The owner invoked `/develop` with this request:

$ARGUMENTS

If the request is empty, ask the owner in Russian what to build and do not start.

Follow `AGENTS.md` and `docs/AGENT_SYSTEM.md`. Run a proportional full cycle:
baseline/Git check and acceptance criteria; fresh upstream check through
`upstream-guardian` if the feature touches integration, UI, themes, materials,
GPUI, HyperGlass, CLI, dependencies, packaging or release; verified-API research
through `researcher`; plan/risks through `architect`; visual spec through
`designer` (if UI); one writer (`engineer`, or `designer` only for an assigned
UI-only scope) implementing in bounded scope; tests/checks through `qa`;
independent review through `reviewer` for substantial changes; fixes until the
gates pass (max three attempts per root cause); docs through `docs`; local
Conventional Commit(s) only if checks pass. Never push or publish. Do not start
frozen 0.2.0 editor extras unless the owner explicitly lifted the freeze.
Report to the owner in Russian in the standard format.
