---
description: Polish rustypad visuals/UX to follow the current RustyFiles direction
agent: orchestrator
---

The owner invoked `/polish` with this UI/UX goal:

$ARGUMENTS

If the goal is empty, ask the owner in Russian what to improve and how it should
feel. Follow `AGENTS.md` and `docs/AGENT_SYSTEM.md`.

Cycle: fresh upstream visual direction check through `upstream-guardian`
(fresh required); current UI/assets inspection; `designer` produces concrete
specs (semantic palette roles, typography, density, states, radii, spacing,
accessibility, scaling) grounded in real RustyFiles/compatible add-ons, not
Notepad mimicry or a new design system; only one writer implements (`engineer`,
or `designer` with exclusive UI scope); preserve document text, selection,
cursor and Undo/Redo across live look updates; real visual verification if
possible and honest manual checklist for the owner (never present mockups as
screenshots); `qa` and independent `reviewer` for substantive changes; docs;
local Conventional Commit if checks pass. Significant visual changes go to the
owner for review before being final. Never push/publish.
