// codechi:test rit
//! Sibling unit tests of `rust_specialized`: among methods of one name on different impls, the impl whose arguments are the
//! wanted ones wins over a blanket instantiation. With no exact impl, the blanket one is kept; with nothing wanted, all are.

use super::rust_specialized::rust_specialized;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::shared::Node;
use ::shared::NodeKind;

/// `impl Wrap<u8>`'s `get` is on line 3; the blanket `impl<T> Wrap<T>`'s is on line 8.
const SRC: &str = "pub struct Wrap<T>(pub T);\nimpl Wrap<u8> {\n    pub fn get(&self) -> u8 {\n        1\n    }\n}\nimpl<T> Wrap<T> {\n    pub fn get(&self) -> u8 {\n        2\n    }\n}\n";

fn gets(ctx: &MemoryContext) -> Vec<Node> {
    let mut found: Vec<Node> = ctx
        .get_nodes_in_file("src/lib.rs")
        .into_iter()
        .filter(|n| n.name == "get" && n.kind == NodeKind::Method)
        .collect();
    found.sort_by_key(|n| n.start_line);
    found
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_concrete_impl_beats_the_blanket_instantiation() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let kept = rust_specialized(gets(&ctx), "u8", cx);
    assert_eq!(
        kept.len(),
        1,
        "{:?}",
        kept.iter().map(|n| n.start_line).collect::<Vec<_>>()
    );
    assert_eq!(kept[0].start_line, 3);
}

/// With no impl for the wanted argument, the blanket instantiation is what is kept.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn with_no_exact_impl_the_blanket_instantiation_is_kept() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let kept = rust_specialized(gets(&ctx), "bool", cx);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].start_line, 8);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn with_no_argument_wanted_every_method_is_kept() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    assert_eq!(rust_specialized(gets(&ctx), "", cx).len(), 2);
}

/// Where substring: an impl whose self type's name contains `where` keeps its arguments, so the concrete impl
/// still wins over the blanket one.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_self_name_containing_where_keeps_its_arguments_for_specialization() {
    let src = "pub struct Somewhere<T>(pub T);\nimpl Somewhere<u8> {\n    pub fn get(&self) -> u8 {\n        1\n    }\n}\nimpl<T> Somewhere<T> {\n    pub fn get(&self) -> u8 {\n        2\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let kept = rust_specialized(gets(&ctx), "u8", cx);
    assert_eq!(
        kept.len(),
        1,
        "{:?}",
        kept.iter().map(|n| n.start_line).collect::<Vec<_>>()
    );
    assert_eq!(kept[0].start_line, 3);
}

/// Control (real where clause): a blanket impl's `where` clause is still cut, so its `T` is the generic one and
/// the concrete `u8` impl wins.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_real_where_clause_is_still_cut_for_specialization_control() {
    let src = "pub struct Holder<T>(pub T);\nimpl Holder<u8> {\n    pub fn get(&self) -> u8 {\n        1\n    }\n}\nimpl<T> Holder<T> where T: Clone {\n    pub fn get(&self) -> u8 {\n        2\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let kept = rust_specialized(gets(&ctx), "u8", cx);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].start_line, 3);
}

/// The trait-method `make` of each impl in `src`, by line.
fn makes(ctx: &MemoryContext) -> Vec<Node> {
    let mut found: Vec<Node> = ctx
        .get_nodes_in_file("src/lib.rs")
        .into_iter()
        .filter(|n| n.name == "make" && n.kind == NodeKind::Method)
        .collect();
    found.sort_by_key(|n| n.start_line);
    found
}

/// The 1-based line of the first `text` in `src`.
fn line_of(src: &str, text: &str) -> u32 {
    let at = src.find(text).expect("the text is written");
    u32::try_from(src[..at].matches('\n').count() + 1).expect("a line")
}

/// Keeps the impl whose trait arguments are `u8` for the wanted `u8` in `src`, and the lines it keeps.
fn specialized_lines(src: &str) -> Vec<u32> {
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    rust_specialized(makes(&ctx), "u8", cx)
        .iter()
        .map(|n| n.start_line)
        .collect()
}

/// Retry (B1 specialization, newline after `for`): `impl Make<u8> for\nWrap<u8>` is the concrete impl, which the fork's
/// `for\s+` reads, so it beats the blanket `impl<T> Make<T> for\nWrap<T>`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_concrete_impl_with_a_newline_after_for_beats_the_blanket() {
    let src = "pub struct Wrap<T>(pub T);\npub trait Make<T> {}\nimpl Make<u8> for\nWrap<u8> {\n    fn make(&self) -> u8 {\n        1\n    }\n}\nimpl<T> Make<T> for\nWrap<T> {\n    fn make(&self) -> u8 {\n        2\n    }\n}\n";
    assert_eq!(specialized_lines(src), vec![line_of(src, "fn make")]);
}

/// Retry (B1 specialization, tab after `for`): `impl Make<u8> for\tWrap<u8>` is read as concrete too.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_concrete_impl_with_a_tab_after_for_beats_the_blanket() {
    let src = "pub struct Wrap<T>(pub T);\npub trait Make<T> {}\nimpl Make<u8> for\tWrap<u8> {\n    fn make(&self) -> u8 {\n        1\n    }\n}\nimpl<T> Make<T> for\tWrap<T> {\n    fn make(&self) -> u8 {\n        2\n    }\n}\n";
    assert_eq!(specialized_lines(src), vec![line_of(src, "fn make")]);
}

/// Retry control (same line, real where clause on the blanket): the concrete impl still wins.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_same_line_concrete_impl_beats_a_blanket_with_a_where_clause_control() {
    let src = "pub struct Wrap<T>(pub T);\npub trait Make<T> {}\nimpl Make<u8> for Wrap<u8> {\n    fn make(&self) -> u8 {\n        1\n    }\n}\nimpl<T> Make<T> for Wrap<T> where T: Clone {\n    fn make(&self) -> u8 {\n        2\n    }\n}\n";
    assert_eq!(specialized_lines(src), vec![line_of(src, "fn make")]);
}

/// Retry control (Somewhere): `impl Make<u8> for Somewhere<u8>` is the concrete impl, its name kept whole.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_somewhere_concrete_impl_beats_the_blanket_control() {
    let src = "pub struct Somewhere<T>(pub T);\npub trait Make<T> {}\nimpl Make<u8> for Somewhere<u8> {\n    fn make(&self) -> u8 {\n        1\n    }\n}\nimpl<T> Make<T> for Somewhere<T> {\n    fn make(&self) -> u8 {\n        2\n    }\n}\n";
    assert_eq!(specialized_lines(src), vec![line_of(src, "fn make")]);
}
