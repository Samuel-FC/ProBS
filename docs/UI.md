# ProBS — UI Concept & Mockups

## Sources of inspiration
- **The original sketch:** `Mockup/ProBS - v0.jpeg`. It has four columns (LED wall, Side screen, Stage, Livestream). Each column has **Live** at the top, a **Transition** button, **Preview** below it, and a lower split with the **scene list** on the left and the **elements/layers** of the selected scene on the right. The livestream column shows a slideshow with child slides and background audio.
- **OBS Studio:** Studio Mode (preview and program with a transition in between), the Scenes and Sources docks (source order = z-order), transform handles on the preview, dockable panels.
- **ProPresenter:**
  - A slide grid coloured by group (Verse, Chorus, Bridge), clicked to go live.
  - Clear buttons for each layer.
  - Timers and Messages panels.
  - Stage display layouts with current/next lyrics, clock and countdown.
  - A library with search.

We take *patterns* from these apps, never their branding, artwork or exact layouts.

## Main window anatomy
```
┌ Toolbar ─────────────────────────────────────────────────────────────────────────────┐
│ ProBS ▸ project   [Studio | Direct]  Transition: Fade 0.5s  [TRANSITION ALL]  [Clear▾] │
│                                                 outputs ● engaged   CPU 18%  ⟳ update │
├──────────────┬──────────────┬──────────────┬──────────────┬──────────────────────────┤
│ LED wall  🔗 │ Side screen🔗│ Stage     🔗 │ Livestream 🔗│  Inspector (contextual)  │
│ 3840×1080·50 │ 1920×1080·50 │ 1920×1080·50 │ DeckLink 1·50│  Transform / Source /    │
│ ┌ LIVE ────┐ │ ┌ LIVE ────┐ │ ┌ LIVE ────┐ │ ┌ LIVE ────┐ │  Style (● overridden     │
│ └──────────┘ │ └──────────┘ │ └──────────┘ │ └──────────┘ │          ○ inherited)    │
│ [Transition] │ [Transition] │  (direct)    │ [Transition] │                          │
│ ┌ PREVIEW ─┐ │ ┌ PREVIEW ─┐ │              │ ┌ PREVIEW ─┐ │                          │
│ └──────────┘ │ └──────────┘ │              │ └──────────┘ │                          │
│ Scenes│Layers│ Scenes│Layers│ Scenes│Layers│ Scenes│Layers│                          │
├──────────────┴──────────────┴──────────────┴──────────────┴──────────────────────────┤
│ Dock tabs: [Lyrics] [Bible] [Media] [Timers & Messages] [Audio]                       │
│ e.g. Lyrics: song search │ slide grid coloured by group │ current/next preview        │
└───────────────────────────────────────────────────────────────────────────────────────┘
```
- **Column header:** screen name, output badge (Placeholder, Display name, DeckLink port, NDI), canvas size and fps, link toggle 🔗, mode override (Inherit/Studio/Direct), output engaged state.
- **Monitors:** Live has a red frame and Preview a green frame, matching the sketch's colour hints. Double-clicking opens the canvas editor.
- **Scene list:** the scene live on this screen is shown red, the preview scene green. Excluded scenes are greyed out with a strike-through.
- **Layer stack:** ordered top to bottom (top = front). Each layer has eye and lock toggles. Components show a badge (⏱ timer, ♪ lyrics, ✝ Bible, 💬 message). Slideshows expand to their child slides.
- **Global controls:** Studio/Direct toggle, global transition, **TRANSITION ALL**, Clear menu (clear lyrics, clear Bible, clear messages, clear all to black or logo).

## Key flows
1. **Switch scene (linked, Studio):** click "Prayer" in any linked column. Every linked studio screen shows Prayer in Preview, and direct screens cut live. Press TRANSITION ALL (or the Stream Deck button) to take everything live.
2. **Edit an element on one screen:** select a layer. The inspector shows its properties: inherited ones with a hollow dot, overridden ones with a filled dot. Changing the font size on Stage only creates an override, and "Reset" goes back to global.
3. **Lyrics:** in the Lyrics tab, search for a song and click a slide. The Current and Next lyric components update on every screen where they are placed. No scene change happens (see REQUIREMENTS).
4. **Bible:** type `Joh 3:16-18`, pick a translation and click a verse. The Verse and Reference components update.
5. **Stage message:** type "5 min" and click Show. It appears only where a Stage Message component is placed.
6. **Update:** a badge appears in the toolbar. The dialog shows the changelog, and Install is disabled while outputs are engaged.

## Mockups
- `mockups/probs-prototype.html`: an interactive single-file prototype (open it in a browser). It is also published as a private Claude artifact; the link is in `PROGRESS.md`. Its views are:
  1. Main window in Studio mode (four columns, as in the sketch)
  2. Direct mode
  3. Lyrics dock (slide grid, live update of the Current/Next components)
  4. Bible dock
  5. Inspector with global vs overridden properties
  6. Screens & Outputs settings (placeholder, display, DeckLink, NDI)
  7. Update dialog and channel setting
  8. Web remote (phone)

## Feedback log
Record Samuel's mockup feedback here, with dates, and the changes it leads to.
- *(none yet)*
