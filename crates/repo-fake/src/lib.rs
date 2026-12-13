//! Repository answers supplied by a test. No filesystem, clock or process is consulted.

mod history;
mod layout;
mod working_tree;

use repo_api::{Answer, RepoError};

pub use history::FakeHistory;
pub use layout::FakeRepo;
pub use working_tree::FakeWorkingTree;

fn answer<T: Clone>(value: Option<&Answer<T>>) -> Answer<T> {
    value.cloned().unwrap_or(Err(RepoError::Unavailable))
}
