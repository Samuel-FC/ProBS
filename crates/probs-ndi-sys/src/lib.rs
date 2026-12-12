//! Bindings to the NDI SDK, loaded at runtime from the installed NDI runtime.
//!
//! The library is opened with `libloading`, so ProBS starts and runs without NDI
//! installed; NDI outputs and inputs are simply unavailable then. The NDI
//! attribution required by the SDK licence appears in the About box.
//!
//! Design: `docs/ARCHITECTURE.md` §7 and §8.

// This crate exists to call C code.
#![allow(unsafe_code)]
