//! `UnsupportedExtensionCount`: one extension in a cold build's discovery skip summary.

/// A lowercase suffix, including its leading dot, and the visible files discovery rejected with that suffix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedExtensionCount {
    /// Discovery's lowercase Node `path.extname` suffix.
    pub ext: String,
    /// Visible, nonexcluded files rejected as unsupported during discovery.
    pub count: usize,
}
