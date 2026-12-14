# Visual arena brief

Goal: make the Goblin Scheduler frontend look like a real, polished product, judged against a fixed rubric.

## Context

React 18 + Vite + Tailwind 3 frontend at `frontend/`. It is a group-availability scheduler: guests mark times on a grid, hosts rank results and finalize a slot. The backend contract must not change. Tailwind content glob and a TSX syntax error were already fixed on the base branch.

Shared findings from a 10-slice visual audit (all candidates get the same evidence):

- Two palettes fight. Tailwind tokens are dark gold/cream/charcoal, but `styles/index.css` and `Button.tsx` still use indigo/pink/slate gradients. The focus ring is indigo.
- `silver-dim` on `void` is about 2.8:1 and fails AA. `crimson` on ruby tint is about 3.9:1. `sapphire-bright` on void is about 2.5:1.
- `ThreeAvailabilityGrid.tsx` is a three.js canvas: 400px tall, no keyboard path, touch scroll trapped, duplicates the list below it, and uses weights 0.5/0.25 while the app uses 1.0/0.6/0.3. It is also the main bundle-size cost.
- Untouched slots default to weight 0 and are saved as "no". "Switch user" keeps the old selections.
- Modals lack role=dialog, Escape, focus trap. Clickable dashboard cards are divs with no keyboard access. Many inputs have no associated label.
- Hero and landing mix three identities: cinematic video, gold luxury, indigo AI-startup.

## Deliverables

Each candidate implements its assigned direction in its own worktree. Required files:

1. `frontend/tailwind.config.js` - tokens (colors, fonts, radii, shadows, animations). Keep the content globs.
2. `frontend/src/styles/index.css` - base canvas, focus style, component classes.
3. `frontend/src/components/Button.tsx`, `Card.tsx`, `Input.tsx` - one primitive set, no contradictory palettes.
4. `frontend/src/pages/LandingPage.tsx` - hero and sections.
5. `frontend/src/pages/PublicEventPage.tsx` - guest join + availability flow; replace the 3D canvas with a DOM slot grid (you may stop importing `ThreeAvailabilityGrid`; do not delete the file).
6. Anything else needed for those screens to build and look coherent.

## Hard constraints

- No new npm dependencies. No backend changes.
- Keep every API call, route path, prop contract and piece of data flow. This is a visual and structural pass, not a feature rewrite.
- Availability states must stay 1.0 / 0.6 / 0.3 / 0.0 and be saved as such.
- Do not edit files outside your worktree.
- Setup: `cd <worktree>\frontend`, `npm install --no-audit --no-fund`.
- Verify: `npx tsc --noEmit` and `npm run build` must pass. Report both outcomes.

## Rubric (used to pick the base)

- R1 Hierarchy: one clear primary action per screen, scannable sections, no competing accents.
- R2 Consistency: a single palette, type scale, radius and component language across the delivered files.
- R3 Legibility: AA contrast for body and meta text, states distinguishable without color alone, keyboard focus visible.
- R4 Product fit: reads as a trustworthy scheduling tool; the guest flow is obvious in five seconds on a phone.
- R5 Build health: tsc and vite build pass, no new deps, no dead imports.

## Report format

PASS or ISSUES or BLOCKED, then: direction one-liner, files changed (paths), tsc result, build result, bundle size if printed, the three strongest choices, the three weakest points, and anything you rejected.
