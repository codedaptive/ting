// codechi:test rit
//! Sibling unit tests of `rust_through_wrapper`: a method declared on a self-wrapper (`self: Pin<&mut Self>`) is the answer
//! through that wrapper; a std wrapper's own method (`Box::as_mut`, `Rc::clone`) has no project candidate, even one with
//! the same name; and a wrapper with no method of its own keeps the candidates it was given.

use super::rust_through_wrapper::rust_through_wrapper;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn method(id: &str, owner: &str, signature: Option<&str>) -> Node {
    let mut m = node(
        id,
        NodeKind::Method,
        "run",
        &format!("{owner}::run"),
        "src/lib.rs",
        Language::Rust,
        1,
    );
    m.signature = signature.map(str::to_string);
    m
}

fn ids(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|n| n.id.as_str()).collect()
}

/// Enhanced control (std wrapper, project namesake): `Box::as_mut` is std's, so a project `as_mut` on `Thing` is not
/// reached through `Box` at all.
#[test]
fn a_std_wrapper_method_has_no_project_candidate_even_with_a_namesake() {
    let ctx = context_of(vec![]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let own = vec![method("thing_as_mut", "Thing", None)];
    let through = rust_through_wrapper("Box", "as_mut", own, None, cx);
    assert!(through.is_empty(), "{:?}", ids(&through));
}

#[test]
fn rc_clone_through_the_wrapper_has_no_project_candidate() {
    let ctx = context_of(vec![]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let own = vec![method("thing_clone", "Thing", None)];
    let through = rust_through_wrapper("Rc", "clone", own, None, cx);
    assert!(through.is_empty(), "{:?}", ids(&through));
}

/// Enhanced control (held wrapped-self winner): a method declared on `self: Pin<&mut Self>` is the answer through
/// `Pin`, ahead of a plain method of the same name on the same owner.
#[test]
fn a_wrapped_self_method_is_the_answer_through_its_wrapper() {
    let ctx = context_of(vec![]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let own = vec![
        method("plain", "Thing", Some("(&self)")),
        method("pinned", "Thing", Some("(self: Pin<&mut Self>)")),
    ];
    let through = rust_through_wrapper("Pin", "run", own, None, cx);
    assert_eq!(ids(&through), vec!["pinned"]);
}

#[test]
fn a_wrapper_with_no_method_of_its_own_keeps_the_candidates_it_was_given() {
    let ctx = context_of(vec![method("other_run", "Other", None)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let own = vec![method("other_run", "Other", None)];
    let through = rust_through_wrapper("Local", "run", own, None, cx);
    assert_eq!(ids(&through), vec!["other_run"]);
}
