//! In-app updates from GitHub Releases.
//!
//! Picks the newest release for the chosen channel (Stable, or RC which includes
//! pre-releases), downloads the zip, verifies its minisign signature against the
//! embedded public key, swaps the app bundle and relaunches. It never installs
//! while outputs are engaged.
//!
//! Design: `docs/RELEASING.md`.
