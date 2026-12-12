//! The ProBS control API: REST and WebSocket on port 7070, OpenAPI docs, an
//! optional bearer token, mDNS (`_probs._tcp`), screen thumbnails and hosting of
//! the web remote.
//!
//! Depends only on `probs-core`. It sends the same `Command`s as the UI to the
//! engine through a channel and forwards engine `Event`s to WebSocket clients,
//! so anything the UI can do, the API can do.
//!
//! Design: `docs/ARCHITECTURE.md` §11.
