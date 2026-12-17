//! `no_caller_rules`: rule 60's "reached with no caller in the index", read from orphans' exclusions.
//!
//! It reads the run's index and files, so it has no unit test. The integration test
//! crates/tessera/tests/tools/xiu_reachable.rs proves its entry-point branch (`zit_xiu_reachable_python_dunder`), its
//! external-member branch (`zit_xiu_reachable_rust_external_member`) and the symbol none of them takes
//! (`zit_xiu_reachable_rust_public_unused`); its requirement, indexed-conformance and constructor branches are not
//! tested yet.

use tool_orphans_graph::conforming_types;
use tool_orphans_graph::counted_uses;
use tool_orphans_rules::exclusion;
use tool_orphans_rules::Exclusion;
use tool_orphans_rules::Implementation;
use tool_orphans_rules::implementation_of;
use tool_orphans_rules::indexed_holder;
use tool_orphans_graph::RunState;
use tool_orphans_model::OrphanNode;
use super::member_use::member_use;
use super::named_use::named_use;
use super::reach_use_of::reach_use_of;
use super::ReachUse;
use std::collections::HashMap;
use graph_data::GraphError;

/// Which of the symbols orphans never reports `s` is, by orphans' own exclusion chain (`exclusion`, first rule
/// first), as `(applied, runtime_or_external)`, adding to `by` what rule 60 lists for it. An entry point is reached
/// from outside. An implementation is reached: a requirement names its used container, an indexed conformance names
/// the member it implements (`member_use`), and an implementation of a member outside the index is reached from
/// outside. A constructor of a used type adds each of its containing types' counted `instantiates` uses. A test
/// stops the chain as it does for orphans, so a test is reached by its own uses alone; naming the used container of
/// a requirement is a pick where the spec is silent.
pub(super) fn no_caller_rules(
    st: &mut RunState<'_>,
    s: &OrphanNode,
    external_by_type: &HashMap<String, Vec<String>>,
    by: &mut Vec<ReachUse>,
) -> Result<(bool, bool), GraphError> {
    match exclusion(st, s, external_by_type)? {
        Exclusion::Entry => Ok((true, true)),
        Exclusion::Implementation => match implementation_of(st, s, external_by_type)? {
            Implementation::Requirement(container) => {
                by.push(named_use(&container));
                Ok((true, false))
            }
            Implementation::Indexed => {
                let types = conforming_types(st, s);
                if let Some(holder) = indexed_holder(st, s, &types)? {
                    by.push(member_use(st, s, &holder)?);
                }
                Ok((true, false))
            }
            Implementation::External => Ok((true, true)),
            Implementation::Unproven(_) => Ok((false, false)),
        },
        Exclusion::Constructor => {
            for t in st.containing.get(&s.id).cloned().unwrap_or_default() {
                for u in counted_uses(st, &t).iter().filter(|u| u.kind == "instantiates") {
                    by.push(reach_use_of(st, u)?);
                }
            }
            Ok((true, false))
        }
        Exclusion::Test | Exclusion::Kept(_) => Ok((false, false)),
    }
}
