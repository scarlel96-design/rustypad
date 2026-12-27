---
description: Run automated checks and independent review of the current rustypad state
agent: orchestrator
---

The owner invoked `/verify` with optional focus:

$ARGUMENTS

Follow `AGENTS.md` and `docs/AGENT_SYSTEM.md`.

1. Baseline: `git status`, current HEAD and diff; note existing unrelated
   changes and do not overwrite them.
2. Run the proportional automated checks actually configured in the project:
   `cargo fmt --all -- --check`, `cargo check --all-targets --locked`,
   `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`,
   `cargo build --locked`, `cargo build --release --locked`, `cargo audit`
   (use project scripts only if they match the documented commands). `qa` may
   run/confirm the checks; report exact observed results and warnings.
3. For uncommitted/nontrivial changes, delegate independent read-only review to
   `reviewer` on the real diff. If no code changed, review the current baseline
   state or last commit only as requested.
4. Do not fix defects inside `/verify`; report failures with evidence and
   propose `/fix` or the next concrete action. Do not commit or push.
5. Update local `.agent/` state if appropriate. Report in Russian: checks run
   with real pass/fail and counts, review findings by severity, residual
   unverified areas, and next action.
