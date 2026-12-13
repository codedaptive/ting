//! One test Jin has registered on a changed file.

/// A test, the changed file it is registered on, and its newest outcome there (`pass`, `fail`, `error`, `none`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JinTest {
    pub test: String,
    pub file: String,
    pub outcome: String,
}
