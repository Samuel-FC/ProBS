//! FFI to the Blackmagic DeckLink SDK.
//!
//! The SDK is a COM-style C++ API, so a small C++ shim (built with the `cc`
//! crate) exposes a C interface that this crate binds. Users install Blackmagic
//! Desktop Video; the driver is never redistributed (see `COPYING.EXCEPTION`).
//!
//! Design: `docs/ARCHITECTURE.md` §8.

// This crate exists to call C/C++ code.
#![allow(unsafe_code)]
