// codechi:test rit
//! Sibling unit tests of `rust_pick_method`: among candidate methods the one in the call-site file wins, then one in a
//! listed file, then the one sharing the longest path prefix with the call site. Equally placed candidates keep the
//! order they were found in, and the pick is an instance-method resolution at the confidence given.

use super::rust_pick_method::rust_pick_method;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn candidate(id: &str, file: &str) -> Node {
    node(
        id,
        NodeKind::Method,
        "run",
        "Thing::run",
        file,
        Language::Rust,
        1,
    )
}

fn call_from(file: &str) -> UnresolvedRef {
    uref(
        "from",
        "run",
        ReferenceKind::Edge(EdgeKind::Calls),
        file,
        Language::Rust,
        3,
    )
}

#[test]
fn a_candidate_in_the_call_site_file_beats_one_elsewhere() {
    let ctx = context_of(vec![]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let methods = [
        candidate("elsewhere", "src/other.rs"),
        candidate("here", "src/lib.rs"),
    ];
    let picked =
        rust_pick_method(&methods, &[], &call_from("src/lib.rs"), 0.85, cx).expect("a pick");
    assert_eq!(picked.target_node_id, "here");
}

/// Enhanced control: a candidate in a listed file beats one that shares only the same directory with the call site.
#[test]
fn a_candidate_in_a_listed_file_beats_one_only_sharing_a_path_prefix() {
    let ctx = context_of(vec![]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let methods = [
        candidate("prefix", "src/x.rs"),
        candidate("listed", "src/y.rs"),
    ];
    let files = ["src/y.rs".to_string()];
    let picked =
        rust_pick_method(&methods, &files, &call_from("src/lib.rs"), 0.85, cx).expect("a pick");
    assert_eq!(picked.target_node_id, "listed");
}

#[test]
fn a_candidate_sharing_more_of_the_call_sites_path_wins() {
    let ctx = context_of(vec![]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let methods = [
        candidate("far", "lib/x.rs"),
        candidate("near", "src/util/a.rs"),
    ];
    let picked = rust_pick_method(&methods, &[], &call_from("src/util/caller.rs"), 0.85, cx)
        .expect("a pick");
    assert_eq!(picked.target_node_id, "near");
}

#[test]
fn equally_placed_candidates_keep_the_first_one_found() {
    let ctx = context_of(vec![]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let methods = [
        candidate("first", "src/lib.rs"),
        candidate("second", "src/lib.rs"),
    ];
    let picked =
        rust_pick_method(&methods, &[], &call_from("src/lib.rs"), 0.85, cx).expect("a pick");
    assert_eq!(picked.target_node_id, "first");
}

#[test]
fn the_pick_is_an_instance_method_resolution_at_the_confidence_given() {
    let ctx = context_of(vec![]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let methods = [candidate("only", "src/lib.rs")];
    let picked =
        rust_pick_method(&methods, &[], &call_from("src/lib.rs"), 0.85, cx).expect("a pick");
    assert_eq!(picked.resolved_by, ResolvedBy::InstanceMethod);
    assert_eq!(picked.confidence, 0.85);
}

#[test]
fn no_candidate_is_no_pick() {
    let ctx = context_of(vec![]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    assert!(rust_pick_method(&[], &[], &call_from("src/lib.rs"), 0.85, cx).is_none());
}
