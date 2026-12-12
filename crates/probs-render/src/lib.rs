//! GPU compositor for every ProBS canvas.
//!
//! Owns the wgpu queue on the render thread. Each frame it loads the latest
//! `Arc<Snapshot>` from `probs-core` lock-free, composites the layers of every
//! canvas that is due (transforms, crop, opacity, YUV→RGB, text, transitions) and
//! hands the program texture to the display surface or the readback ring for
//! DeckLink and NDI. It must never wait on the UI thread.
//!
//! Design: `docs/ARCHITECTURE.md` §6.
