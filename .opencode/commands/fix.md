---
description: Reproduce, diagnose and fix a rustypad bug with a regression test and review
agent: orchestrator
---

The owner invoked `/fix` with this report:

$ARGUMENTS

If the report is empty, ask the owner in Russian what goes wrong and how to
reproduce it. Follow `AGENTS.md` and `docs/AGENT_SYSTEM.md`.

Cycle: baseline/Git check; reproduce safely without real user documents (use
isolated temp dirs/`RUSTYPAD_CONFIG_DIR`, never main RustyFiles settings);
diagnose root cause (`researcher` for APIs/dependencies when needed);
implement the smallest safe fix in bounded scope (one writer); add a regression
test that fails without the fix; run relevant checks including tests; invoke
`reviewer` for data-safety, concurrency, Windows API or non-trivial risk; fix
findings until gates pass (max three attempts per cause); update affected docs;
make a local `fix:` Conventional Commit if green. Never push/publish. Report in
Russian in the standard format, separating verified facts from remaining
manual checks.
