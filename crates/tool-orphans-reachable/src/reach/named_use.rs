//! `named_use`: a `by` entry that names a node rather than a use of it.
//!
//! A one-expression builder with no test of its own; it is reached only from `no_caller_rules`' requirement and
//! indexed-conformance branches and `member_use`, which no test reaches yet.

use tool_orphans_model::OrphanNode;
use super::ReachUse;

/// The entry naming `n` at its first line with kind `reference`, as rule 60 names the interface member a reached
/// implementation implements. Such an entry is never a guess.
pub(super) fn named_use(n: &OrphanNode) -> ReachUse {
    ReachUse { source: Some(n.id.clone()), file: n.path.clone(), line: n.start_line, kind: "reference", guess: false }
}
