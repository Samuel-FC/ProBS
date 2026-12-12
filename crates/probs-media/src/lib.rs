//! Media sources: images, video, slideshows, cameras, DeckLink/NDI input and
//! screen capture.
//!
//! Media is always referenced by path and never cached or copied. Image sources
//! watch their parent directory so files replaced by Dropbox reload live, keeping
//! the last good frame while a new file is still being written. One decoder per
//! source is shared by every placement, so the same video stays in sync across
//! screens.
//!
//! Design: `docs/ARCHITECTURE.md` §7.
