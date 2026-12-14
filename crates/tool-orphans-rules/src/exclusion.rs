//! `exclusion`: the per-symbol exclusion chain (fork orphans.ts `findOrphans`, "classify"). Its result type,
//! `Exclusion`, is in exclusion_kind.rs.

use super::is_entry::is_entry;
use super::is_test::is_test;
use super::member_check::member_check;
use super::member_check::MemberCheck;
use tool_orphans_graph::RunState;
use super::member_check::used_container;
use tool_orphans_model::OrphanNode;
use std::collections::HashMap;
use graph_data::GraphError;

/// Names the constructor exclusion applies to.
const CONSTRUCTOR_NAMES: [&str; 4] = ["constructor", "init", "__init__", "new"];

/// The first exclusion rule that takes `s`, in order: a test, an entry point, an implementation (`member_check` over
/// `external_by_type`), or a constructor of a used type. When none does, `Kept` with the external conformances
/// `member_check` found for its entry.
pub fn exclusion(
    st: &mut RunState<'_>,
    s: &OrphanNode,
    external_by_type: &HashMap<String, Vec<String>>,
) -> Result<Exclusion, GraphError> {
    if is_test(st, s)? {
        return Ok(Exclusion::Test);
    }
    if is_entry(st, s)? {
        return Ok(Exclusion::Entry);
    }
    let external = match member_check(st, s, external_by_type)? {
        MemberCheck::Implementation => return Ok(Exclusion::Implementation),
        MemberCheck::Unproven(external) => external,
    };
    if CONSTRUCTOR_NAMES.contains(&s.name.as_str()) && used_container(st, s) {
        return Ok(Exclusion::Constructor);
    }
    Ok(Exclusion::Kept(external))
}

/// Which exclusion rule took one added symbol, or that none did.
#[derive(Debug, PartialEq)]
pub enum Exclusion {
    /// A test, or inside one.
    Test,
    /// An entry point the runtime calls.
    Entry,
    /// An implementation (or a requirement of a used container).
    Implementation,
    /// A constructor of a used type.
    Constructor,
    /// Not excluded; with the external types its containing types conform to, when there are any.
    Kept(Option<Vec<String>>),
}
