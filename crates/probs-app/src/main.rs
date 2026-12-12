//! The ProBS application.
//!
//! Wires every subsystem together: the winit/AppKit event loop and the egui
//! control window on the main thread, the engine actor, the render thread,
//! media workers, the audio thread and the API runtime.
//!
//! Design: `docs/ARCHITECTURE.md` §6.

mod fonts;
mod gpu;
mod menu;
mod shell;
mod theme;
mod ui;

fn main() -> anyhow::Result<()> {
    shell::run()
}
