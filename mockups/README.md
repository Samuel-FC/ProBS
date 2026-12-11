# ProBS mockups

## Live prototype (interactive design canvas)
**https://claude.ai/artifact/FixLoxogVqaK9v888kCkm9** is a private Claude design canvas owned by Samuel. Its slug is `773b8a8f-55a1-4dd7-b9c1-184c6ee15214`.

The `canvas/` folder holds a copy of its sources (`*.dc.html` artboards and `canvas.json`). They need the canvas runtime (`support.js`), so view them through the link above rather than opening the files directly. To change a board in a later session, edit the artifact (read → edit → publish), then copy the files back here.

| Board | Interactive | What it shows |
|---|---|---|
| `Main.dc.html` | yes | The main window, following the sketch: four screen columns (LED wall, Side screen, Stage, Livestream), each with Live, Transition, Preview, scene list and layer stack. It also has the global Studio/Direct toggle, TRANSITION ALL, the link toggles, the Stage set to Direct with an override and Prayer excluded, an inspector with inherited and overridden properties tied to the Stage countdown, and the lyrics dock with a slide grid that updates Current/Next everywhere. |
| `Components.dc.html` | no | Shared components: one global definition and its per-screen placements with overrides (countdown, lyrics) |
| `Bible.dc.html` | yes | Bible dock: NL/EN reference parsing, translation switch (Statenvertaling, WEB, KJV), verse slides, verse and reference components |
| `Settings.dc.html` | yes | Screens & Outputs: per-screen canvas, fps, mode override, and **several outputs per screen** (display, DeckLink, NDI); placeholder screens; the hardware detected on this Mac |
| `Update.dc.html` | yes | Update dialog: Stable/RC channel, changelog, live guard (install blocked while outputs are engaged) |
| `Remote.dc.html` | yes | Web remote on a phone: scenes, Transition All, lyrics prev/next/clear, timer, stage message |

## Original sketch
`../Mockup/ProBS - v0.jpeg`

## Design language (v1)
- A dark pro-app theme: ground `#0f1115`, panels `#171a20`, borders `#262b33`, text `#e6e8eb`, muted `#a3abb7`.
- Live is red (`#e5484d` border, `#c62a2f` fill), Preview green (`#30a46c` / `#1f7a4d`), Transition purple (`#6e3fb5` / `#8e4ec6`), and selection and links blue (`#2c4a6e` / `#8ab4f8`).
- Type is Inter for the UI and JetBrains Mono for timecodes and numbers.
- Sample content is public-domain only: Amazing Grace, and Bible texts from the Statenvertaling, WEB and KJV.
