// codechi:test rit
//! `gate_rust_scope`: a bare Rust name's answer stands only when the name is in scope where it is written.

use super::ReferenceResolver;
use crate::test_support::RustCaller;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

fn answer(r: &UnresolvedRef, id: &str) -> Option<ResolvedRef> {
    Some(ResolvedRef::new(r, id, 0.9, ResolvedBy::ExactMatch))
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_answer_in_scope_stands_and_one_out_of_scope_is_dropped() {
    let p = RustCaller::new();
    let resolver = ReferenceResolver::new(&p.ctx);
    let take = p.at("take", CALLS, 7, 4);
    let take_id = p.named("src/util.rs", "take").id;
    assert_eq!(resolver.gate_rust_scope(answer(&take, &take_id), &take).map(|a| a.target_node_id), Some(take_id));
    let private = p.at("private_helper", CALLS, 9, 4);
    let private_id = p.named("src/util.rs", "private_helper").id;
    assert_eq!(resolver.gate_rust_scope(answer(&private, &private_id), &private), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_supertype_a_use_takes_from_std_is_never_a_project_namesake() {
    let p = RustCaller::new();
    let resolver = ReferenceResolver::new(&p.ctx);
    let display = p.at("Display", ReferenceKind::Edge(EdgeKind::Implements), 18, 5);
    let thing = p.named("src/caller.rs", "Thing").id;
    assert_eq!(resolver.gate_rust_scope(answer(&display, &thing), &display), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn paths_and_other_languages_pass() {
    let p = RustCaller::new();
    let resolver = ReferenceResolver::new(&p.ctx);
    let private_id = p.named("src/util.rs", "private_helper").id;
    let path = p.at("crate::util::private_helper", CALLS, 9, 4);
    assert!(resolver.gate_rust_scope(answer(&path, &private_id), &path).is_some());
    let mut swift = p.at("private_helper", CALLS, 9, 4);
    swift.language = Language::Swift;
    assert!(resolver.gate_rust_scope(answer(&swift, &private_id), &swift).is_some());
    assert!(resolver.gate_rust_scope(None, &swift).is_none());
}
