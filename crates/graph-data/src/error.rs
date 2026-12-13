use std::fmt;

/// Failures a graph client can handle without linking a database driver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    ReadOnly,
    StaleLayer { layer: crate::LayerId, pinned: Option<u64>, base: u64 },
    Busy(String),
    Unreadable(String),
    InvalidRow(String),
    ReservedPin,
    Backend(String),
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadOnly => f.write_str("the graph was opened for reading"),
            Self::StaleLayer { layer, pinned, base } => {
                write!(f, "stale layer {} (pin {pinned:?}, base {base})", layer.display())
            }
            Self::ReservedPin => f.write_str("metadata cannot change the base pin"),
            Self::Busy(s) | Self::Unreadable(s) | Self::InvalidRow(s) | Self::Backend(s) => f.write_str(s),
        }
    }
}
impl std::error::Error for GraphError {}
