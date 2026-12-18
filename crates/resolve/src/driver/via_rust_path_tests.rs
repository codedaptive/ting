// codechi:test rit
//! `via_rust_path`: a Rust path resolved through the modules, at 0.9 by import.

use super::ReferenceResolver;
use crate::test_support::RustCaller;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_crate_path_is_the_modules_item_by_import() {
    let p = RustCaller::new();
    let resolver = ReferenceResolver::new(&p.ctx);
    let got = resolver.via_rust_path(&p.at("crate::util::other", CALLS, 14, 12)).expect("an edge");
    assert_eq!(got.target_node_id, p.named("src/util.rs", "other").id);
    assert_eq!((got.confidence, got.resolved_by), (0.9, ResolvedBy::Import));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_bare_name_a_type_path_and_other_languages_fall_through() {
    let p = RustCaller::new();
    let resolver = ReferenceResolver::new(&p.ctx);
    assert!(resolver.via_rust_path(&p.at("take", CALLS, 7, 4)).is_none());
    assert!(resolver.via_rust_path(&p.at("Mode::new", CALLS, 14, 12)).is_none());
    let mut swift = p.at("crate::util::other", CALLS, 14, 12);
    swift.language = Language::Swift;
    assert!(resolver.via_rust_path(&swift).is_none());
}
