//! `Reach`: what `find_reach` found for one symbol. Named `reach_type.rs` because the folder is `reach`.
//!
//! A plain data type, so it has no test; the integration test crates/tessera/tests/tools/xiu_reachable.rs reads it
//! through `answer_reachable`.

use super::ReachUse;

/// Who reaches one symbol (server spec rule 60): the uses, in the order found, whether it is reached, and whether a
/// caller may sit outside what the asker's folder holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reach {
    pub reached: bool,
    pub by: Vec<ReachUse>,
    pub from_outside: bool,
}
