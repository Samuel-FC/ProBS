# ProBS — Project Tracking (Trello)

- **Board:** "ProBS" in the **AVIOZ** workspace. It is private.
- **Board URL:** _filled in after creation_
- **Board id:** _filled in after creation_

## Structure
- **Lists (workflow):**
  1. **Backlog**: everything not scheduled yet.
  2. **To Do**: the current milestone.
  3. **In Progress**
  4. **Testing**: merged to `test` and in an rc build.
  5. **Done**: released, or verified on `main`.
- **Category labels:** Foundation, Distribution & Updates, Core Model, Render Engine, Outputs, Inputs & Media, Audio, Components, Lyrics, Bible, API & Control, UI/UX, Docs.
- **Milestone labels:** M0 to M8, plus Later.
- **Card naming:** `<ID> · <title>`, with IDs as in `PLAN.md` (e.g. `M2-05 · Image source with ImageIO decode and live reload`).
- **Card body:** goal, acceptance criteria and a link to the relevant doc section.

## Working agreement (for humans and Claude sessions)
- When you start a task, move its card to **In Progress**, and say so in the `PROGRESS.md` session log.
- When it is merged to `dev`, keep the card in **In Progress**, or add a comment with the PR link.
- When it is merged to `test` (an rc is published), move the card to **Testing** and comment with the rc version.
- When it is released on `main`, or verified, move the card to **Done**.
- When a milestone is finished, move the next milestone's cards from **Backlog** to **To Do**.

## IDs (for API use by Claude)
_filled in after creation: list ids and label ids_
