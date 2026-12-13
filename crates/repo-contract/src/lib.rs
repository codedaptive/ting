//! Public checks for repository adapters and stand-ins. Callers supply the fixtures.

mod history;
mod layout;
mod tree;

pub use history::*;
pub use layout::*;
pub use tree::*;

use repo_api::{IndexChanges, PendingChangeCounts};
use std::path::Path;

/// Check inline and bounded reads of the same index, then a zero-budget read.
pub fn index_changes<I: IndexChanges>(reader: &I, expired: &I, root: &Path) {
    let counts = PendingChangeCounts {
        added: 1,
        modified: 1,
        removed: 1,
    };
    assert_eq!(reader.count(root), Ok(counts));
    assert_eq!(reader.measure(root), Ok(Some(counts)));
    assert_eq!(expired.measure(root), Ok(None));
    assert_eq!(expired.count(root), Ok(counts));
}
