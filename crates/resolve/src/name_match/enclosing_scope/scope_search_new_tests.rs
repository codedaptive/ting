// codechi:test rit
use super::receiver_kind::ReceiverKind;
use super::scope_search::ScopeSearch;
use ::resolve_base::{context::MemoryContext, test_support::{node, uref}};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn ids(found: Option<&Vec<&Node>>) -> Vec<String> {
    found.into_iter().flatten().map(|n| n.id.clone()).collect()
}

// Fork name-matcher.ts:14266-14278: keyed by owner and by the owner's simple name, members of the name only.
#[test]
fn zut_indexes_members_of_the_name_by_owner() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "save", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    let candidates = [
        node("deep", NodeKind::Method, "save", "pkg::Owner::save", "a.py", Language::Python, 1),
        node("flat", NodeKind::Method, "save", "Owner::save", "b.py", Language::Python, 1),
        node("top", NodeKind::Function, "save", "save", "c.py", Language::Python, 1),
        node("lead", NodeKind::Function, "save", "::save", "c.py", Language::Python, 1),
        node("other", NodeKind::Method, "save", "Owner::save_all", "a.py", Language::Python, 1),
    ];
    let refs: Vec<&Node> = candidates.iter().collect();
    let search = ScopeSearch::new(&r, &refs, &ctx, ReceiverKind::This);
    assert_eq!(ids(search.by_owner.get("pkg::Owner")), ["deep"]);
    assert_eq!(ids(search.by_owner.get("Owner")), ["flat"]);
    assert_eq!(ids(search.by_owner_name.get("Owner")), ["deep", "flat"]);
    assert_eq!(search.by_owner.len(), 2);
    assert_eq!(search.by_owner_name.len(), 1);
}
