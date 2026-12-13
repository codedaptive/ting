//! A short alias for a fixture root whose own path is too long for a state socket under it.
use std::path::PathBuf;

/// A symlink in the checkout root pointing at a fixture root whose own path is too long for a
/// state socket under it; the symlink is removed on drop.
pub struct ShortRoot(pub PathBuf);
