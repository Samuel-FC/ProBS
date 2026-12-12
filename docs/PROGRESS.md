# ProBS — Progress & Handoff Log

> **Every session:** read `CLAUDE.md` first, then this file. Before you stop (or when context runs low), update **Current status**, **Next steps** and the **Session log**.

## Current status
- **Phase:** **M0 (Foundation & delivery pipeline) is in progress**. M0-01 (toolchain and dev setup) and M0-02 (workspace scaffold) are done. M0-03 (app shell) is built, and Samuel verified the menu bar. Bundling the Inter and JetBrains Mono fonts finishes it (Samuel's decision, 2026-12-12).
- **Code:** the Cargo workspace is scaffolded: 13 crates under `crates/` plus `xtask`, with shared lints (ARCHITECTURE §3, ADR-013). The crates hold only their doc comments. Real code so far: `probs_core::VERSION`, the **app shell** in `probs-app` (winit event loop, native menu bar via muda, wgpu device, egui control window with the dark theme, a status bar, About and Check for Updates dialogs), and `cargo xtask` with `bundle` and `dist` stubs. 6 tests, including an offscreen GPU render of the UI. Rust 1.100.1 is pinned in `rust-toolchain.toml`.
- **Branches:** `main`, `test` and `dev` all point to the bootstrap commit. Work continues on `dev`.
- **Repo:** public at `github.com/Samuel-FC/ProBS`.
- **Trello:** https://trello.com/b/cGOZCpgv/probs has 93 cards. M0-01 and M0-02 are in **Done**, M0-03 is in **In Progress** (menu verified; fonts still to do), the other 13 M0 cards are in **To Do**, and M1–M8 and Later are in **Backlog**. IDs are in `TRACKING.md`.
- **Mockup canvas:** https://claude.ai/artifact/FixLoxogVqaK9v888kCkm9 (private; sources in `mockups/canvas/`)

## Next steps (in order)
1. ~~M0-01~~ done in session 2.
2. ~~M0-02~~ done in session 2.
3. **Next: finish M0-03 by shipping the UI fonts.** Samuel verified the menu bar and decided to bundle the mockup fonts (REQUIREMENTS §2, Later decisions; ADR-014).
   - Download the latest official releases: Inter from github.com/rsms/inter, JetBrains Mono from github.com/JetBrains/JetBrainsMono. Check that both are SIL OFL 1.1.
   - Put the font files and their `OFL.txt` licence texts in `crates/probs-app/assets/fonts/`, and load them with `include_bytes!` into egui `FontDefinitions`: Inter as Proportional, JetBrains Mono as Monospace. Keep egui's default fonts as fallbacks for symbols and emoji.
   - egui 0.38 may or may not render variable fonts well, so prefer static TTFs (Inter Regular and SemiBold, JetBrains Mono Regular).
   - Re-run the snapshot test (`PROBS_UI_SNAPSHOT_DIR`) and look at the images. The missing-glyph check must still pass.
   - Note the fonts and their licences for the M0-14 third-party notices.
   - Then move M0-03 to Done. Screenshots of the real window should work after Samuel's VS Code restart; try `screencapture -x <file>`.
4. **M0-04:** logging. Replace the `eprintln!` in `gpu.rs` (surface recreation) with `tracing`, add a Help → Reveal Logs item to `menu.rs`, and route the `anyhow` error from `main` into the crash log.
5. **M0-05 to M0-07:** xtask bundle and dist, and the signing certificate. Ask Samuel to run the one-time secret setup together, since it needs secrets that must stay out of the chat.
6. **M0-08 to M0-11:** workflows and rulesets with required checks.
7. **M0-12 / M0-13:** updater and update UI.
8. **M0-16:** end-to-end test (rc.1, then rc.2).
9. Collect the open items in `REQUIREMENTS.md` §4 from Samuel when they are relevant: screen resolutions in M2, the DeckLink model in M7, Bible licences in M5, and the ProPresenter version in M4.

## Open questions for Samuel
See `REQUIREMENTS.md` §4.

## Session log

### Session 2 (2026-12-12): M0-01 toolchain, M0-02 workspace, M0-03 app shell
**M0-03, app shell:**
- Dependencies (root `Cargo.toml`): egui, egui-winit and egui-wgpu 0.38.0, wgpu 30.0.2 and winit 0.30.13, pinned as one set because egui-wgpu is built against exactly those (crates.io already has wgpu 31 and a winit 0.31 beta). Plus muda 0.22.2 (menu bar), pollster and anyhow.
- Code in `crates/probs-app/src/`: `shell.rs`, `gpu.rs`, `menu.rs`, `theme.rs` and `ui.rs` (ARCHITECTURE §3). Decisions in ADR-014: native menu bar, our own Quit item, no Edit menu yet, egui dialogs, always-dark theme.
- Gotchas found in egui 0.38:
  - Fonts are opt-in (`default_fonts`); without them all text was boxes.
  - `TexturesDelta` must be drained, or it panics in debug builds.
  - Panels are `Panel::top/bottom(..).show(ui, ..)` inside `ctx.run_ui`.
  - `Id::new` is deprecated (`Id::unique`).
- Found and fixed an idle redraw loop (about 90% CPU, around 105 frames/s with nothing changing). Two causes:
  1. egui-winit answers `RedrawRequested` itself with "repaint". The shell now handles `RedrawRequested` without passing it to egui.
  2. A hidden window returns `Occluded`, and the old code retried right away. `WindowSurface::acquire` now returns `Frame`, `Retry` (outdated, lost or timeout) or `Skip` (occluded). Idle CPU is now 0.0%.
  - Re-check after shell changes: run the app, then `ps -o %cpu= -p <pid>`.
- Tests: menu-id round trip, WCAG contrast of the palette, dark visuals, and `renders_the_ui_offscreen`. That last one renders the real UI on the GPU (main window, About, Check for Updates, both dialogs) with `MissingGlyphPolicy::Panic` and checks a pixel's colour. With `PROBS_UI_SNAPSHOT_DIR` set it also saves the frames as images (DEV_SETUP §6). The snapshots were checked by eye this session.
- The app ran on the dev Mac with no errors. Screenshots of the real window and reading the menu through System Events were blocked: Screen Recording only takes effect after VS Code restarts, and Accessibility is not granted. Samuel checks the native menu bar by hand.
- Samuel verified the menu bar and dialogs in the running app, and decided to **ship Inter and JetBrains Mono**. This finishes M0-03 next session.
- Samuel granted VS Code the Screen Recording permission. It becomes active after the VS Code restart at the end of this session. Accessibility (reading menus through System Events) is still not granted.
- **Session 2 ends here** (VS Code restart). Next: the fonts, to finish M0-03 (Next steps, item 3).

**M0-02, workspace scaffold:**
- Root `Cargo.toml`: resolver 3, edition 2024, `rust-version` 1.100, licence `GPL-3.0-only`, `publish = false`, version `0.0.0` (the real one is injected at release time), shared `[workspace.lints]`, release profile `lto = "thin"` and `codegen-units = 1`, dependencies optimised in debug builds. Also `.cargo/config.toml` (the `cargo xtask` alias) and `clippy.toml`. Details: ARCHITECTURE §3 and ADR-013.
- Crates: `probs-app` (bin `ProBS`), `probs-core`, `-render`, `-media`, `-output`, `-platform-macos`, `-decklink-sys`, `-ndi-sys`, `-audio`, `-lyrics`, `-bible`, `-api`, `-updater`, plus `xtask`. The three FFI and platform crates allow `unsafe`.
- Found out that Cargo 1.100 warns about unused dependencies and unused workspace-dependency entries. So only `probs-app` → `probs-core` is wired for now; every other edge is added by the task that first uses it.
- Verified:
  - A clean build of all 14 packages has 0 warnings.
  - clippy `--all-targets -D warnings` and `fmt --check` are clean.
  - `cargo test` and `cargo nextest run` pass (1 test, `version_is_semver_shaped`).
  - `PROBS_VERSION=0.1.0-rc.1` triggers a rebuild and the binary prints it.
  - `cargo xtask` exits 0 for help, 1 for the stubs and 2 for an unknown task.
  - A throwaway copy confirmed that the lints fire: unsafe is denied in core but allowed in the FFI crates, an unsafe block without a `SAFETY` comment is flagged, and so are `unwrap` and `dbg!`.
- Trello: M0-02 moved to Done.

**M0-01, toolchain:**
- Installed rustup 1.29.3 with the stable toolchain (Rust 1.100.1, plus rust-analyzer and rust-src) using the checksum-verified `rustup-init`. It added `. "$HOME/.cargo/env"` to `~/.zshenv`, `~/.profile` and `~/.bash_profile`.
- Installed cargo-nextest 0.9.152, git-cliff 2.14.2 and minisign 2.0.1 with Homebrew. They come prebuilt and don't pull in Homebrew's rust.
- Added `rust-toolchain.toml`, pinned to 1.100.1 (ADR-012). The pinned toolchain installs automatically inside the repo.
- Wrote `docs/DEV_SETUP.md`, and linked it from README and CLAUDE.md.
- Trello: M0-01 moved to Done.

### Session 1 (2026-12-11/12): planning
- Gathered requirements through six rounds of multiple-choice Q&A, recorded in `REQUIREMENTS.md`.
- Wrote PLAN, ARCHITECTURE, DECISIONS (ADR-001 to ADR-010), RELEASING, UI and TRACKING. Added LICENSE (GPL-3.0), COPYING.EXCEPTION and .gitignore.
- Created the branches `dev` and `test` and made the repo public. Created the ruleset `protect-main-and-test` (id 29332407): PR required, merge commits only, no force-push or deletion, no bypass. See RELEASING.md.
- Built an interactive design canvas with 6 boards (Main, Components, Bible, Settings, Update, Remote). Link: https://claude.ai/artifact/FixLoxogVqaK9v888kCkm9 (artifact slug `773b8a8f-55a1-4dd7-b9c1-184c6ee15214`). Sources are copied to `mockups/canvas/`.
- While designing, the screen model changed to **several outputs per screen** (`outputs: Vec<OutputBinding>`), replacing the single target and `mirror_of`. See ARCHITECTURE §4 and ADR-011.
- Created the Trello board https://trello.com/b/cGOZCpgv/probs with 5 lists and 23 labels. All 93 cards (M0 to M8 plus Later) are labelled by milestone and category. M0 is in To Do; the rest is in Backlog. The read-back of the label counts matched.
- Notes:
  - Rust is **not installed** on the dev Mac yet (M1 Pro, 16 GB, macOS 27). Only the Xcode Command Line Tools are present, which is enough because we don't need full Xcode.
  - `gh` is signed in as Samuel-FC.
  - The repo is public, so the git author email on commits is visible. Samuel can switch to the GitHub noreply address (`git config user.email`) if wanted.
- **Session 1 ends here.** Next session: M0-01 (install Rust). Ask Samuel to review the mockup canvas and confirm ADR-011.
