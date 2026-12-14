use std::fmt;

/// Failures a graph client can handle without linking a database driver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    /// A writer tried to change a graph opened for reading.
    ReadOnly,
    /// The named layer has no pin or its pin differs from the current base revision.
    StaleLayer { layer: crate::LayerId, pinned: Option<u64>, base: u64 },
    /// Another operation holds a lock. The caller can retry later.
    Busy(String),
    /// The requested index or its search statistics cannot be read.
    Unreadable(String),
    /// A stored row could not be decoded or a supplied row could not be encoded.
    InvalidRow(String),
    /// An ordinary metadata write tried to change the base revision pin.
    ReservedPin,
    /// The graph implementation reported another failure. The text gives its diagnosis.
    Backend(String),
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadOnly => write!(f, "the index was opened for reading; writes need the builder"),
            Self::StaleLayer { layer, pinned: Some(pinned), base } => write!(
                f,
                "the overlay at {} is pinned to base content revision {pinned}, but its base is at {base}; \
                 rebuild the overlay",
                layer.path().display()
            ),
            Self::StaleLayer { layer, pinned: None, base } => write!(
                f,
                "the overlay at {} is not pinned to a base content revision (its base is at {base}); \
                 rebuild the overlay",
                layer.path().display()
            ),
            Self::ReservedPin => write!(
                f,
                "the overlay's base pin is set by `create`, `write_batch_pinned` or `write_batch_with_metadata`; `set_metadata` does not write it"
            ),
            Self::Busy(s) | Self::Unreadable(s) | Self::InvalidRow(s) | Self::Backend(s) => f.write_str(s),
        }
    }
}
impl std::error::Error for GraphError {}
