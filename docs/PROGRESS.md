# ProBS — Progress & Handoff Log

> **Every session:** read `CLAUDE.md` first, then this file. Before you stop (or when context runs low), update **Current status**, **Next steps** and the **Session log**.

## Current status
- **Phase:** **M0 (Foundation & delivery pipeline) is in progress**. M0-01 (toolchain and dev setup) and M0-02 (workspace scaffold) are done.
- **Code:** the Cargo workspace is scaffolded: 13 crates under `crates/` plus `xtask`, with shared lints (ARCHITECTURE §3, ADR-013). The crates hold only their doc comments. Real code so far: `probs_core::VERSION` (with a test), a placeholder `main` that prints the version, and `cargo xtask` with `bundle` and `dist` stubs. Rust 1.100.1 is pinned in `rust-toolchain.toml`.
- **Branches:** `main`, `test` and `dev` all point to the bootstrap commit. Work continues on `dev`.
- **Repo:** public at `github.com/Samuel-FC/ProBS`.
- **Trello:** https://trello.com/b/cGOZCpgv/probs has 93 cards. M0-01 and M0-02 are in **Done**, the other 14 M0 cards are in **To Do**, and M1–M8 and Later are in **Backlog**. IDs are in `TRACKING.md`.
- **Mockup canvas:** https://claude.ai/artifact/FixLoxogVqaK9v888kCkm9 (private; sources in `mockups/canvas/`)

## Next steps (in order)
1. ~~M0-01~~ done in session 2.
2. ~~M0-02~~ done in session 2.
3. **M0-03 / M0-04:** hello window and logging. M0-03 adds the first third-party dependencies (winit, egui, egui-winit, egui-wgpu, wgpu) to the root `[workspace.dependencies]`; check their current versions on crates.io first.
4. **M0-05 to M0-07:** xtask bundle and dist, and the signing certificate. Ask Samuel to run the one-time secret setup together, since it needs secrets that must stay out of the chat.
5. **M0-08 to M0-11:** workflows and rulesets with required checks.
6. **M0-12 / M0-13:** updater and update UI.
7. **M0-16:** end-to-end test (rc.1, then rc.2).
8. Collect the open items in `REQUIREMENTS.md` §4 from Samuel when they are relevant: screen resolutions in M2, the DeckLink model in M7, Bible licences in M5, and the ProPresenter version in M4.

## Open questions for Samuel
See `REQUIREMENTS.md` §4.

## Session log

### Session 2 (2026-12-12): M0-01 toolchain, M0-02 workspace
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
