//! The ProBS application.
//!
//! Wires every subsystem together: the winit/AppKit event loop and the egui
//! control window on the main thread, the engine actor, the render thread,
//! media workers, the audio thread and the API runtime.
//!
//! Design: `docs/ARCHITECTURE.md` §6.

fn main() {
    // Placeholder until M0-03 adds the winit + egui + wgpu window.
    println!("ProBS {}", probs_core::VERSION);
}
