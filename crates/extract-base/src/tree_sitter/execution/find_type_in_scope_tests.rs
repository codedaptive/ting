// codechi:test rit
// Fork 4fdda779: src/extraction/tree-sitter.ts:8419-8564 and __tests__/rust-impl-review-parity.test.ts:90-291.
use crate::rust::RustExtractor;
use crate::tree_sitter::extract_tree_sitter;
use ::shared::{EdgeKind, NodeKind, ReferenceKind};

fn linked_lines(path: &str, source: &str) -> Vec<u32> {
    let result = extract_tree_sitter(path, source, &RustExtractor::default());
    result.unresolved_references.iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Implements))
        .map(|r| result.nodes.iter().find(|n| n.id == r.from_node_id && n.kind == NodeKind::Struct).unwrap().start_line)
        .collect()
}

#[test]
fn frey_sibling_bare_head_searches_outward_past_module_boundaries() {
    assert_eq!(linked_lines("src/lib.rs", "struct X;
mod m { fn f() { impl T for X {} } }"), [1]);
}

#[test]
fn frey_sibling_declaration_beats_use_in_the_same_scope() {
    assert_eq!(linked_lines("src/lib.rs", "mod m { pub struct X; }
use m::X;
struct X;
impl T for X {}"), [3]);
}

#[test]
fn frey_sibling_self_and_super_anchor_at_modules() {
    assert_eq!(linked_lines("src/lib.rs", "struct X;
mod m {
struct Y;
impl A for self::Y {}
impl B for super::X {}
}"), [3, 1]);
}

#[test]
fn frey_sibling_crate_stripped_reading_wins_over_inline_module() {
    assert_eq!(linked_lines("src/m.rs", "mod m { pub struct X; }
struct X;
impl T for crate::m::X {}"), [2]);
}

#[test]
fn frey_sibling_crate_as_written_reading_is_fallback() {
    assert_eq!(linked_lines("src/m.rs", "mod m { pub struct X; }
impl T for crate::m::X {}"), [1]);
}

#[test]
fn frey_sibling_leading_absolute_path_never_selects_local_type() {
    assert!(linked_lines("src/lib.rs", "mod remote { pub struct X; }
impl T for ::remote::X {}").is_empty());
}

#[test]
fn frey_sibling_wildcard_use_binds_nothing() {
    assert!(linked_lines("src/lib.rs", "mod m { pub struct X; }
use m::*;
impl T for X {}").is_empty());
}

#[test]
fn frey_sibling_cyclic_uses_terminate_without_binding() {
    assert!(linked_lines("src/lib.rs", "mod a { pub use super::b::X; }
mod b { pub use super::a::X; }
use a::X;
impl T for X {}").is_empty());
}

#[test]
fn frey_sibling_eight_use_rewrites_succeed_but_nine_do_not() {
    for count in [8, 9] {
        let mut source = String::from("mod m { pub struct X; }
");
        for i in 1..=count {
            let from = if i == 1 { "m::X".to_string() } else { format!("A{}", i - 1) };
            source.push_str(&format!("use {from} as A{i};\n"));
        }
        source.push_str(&format!("impl T for A{count} {{}}"));
        assert_eq!(linked_lines("src/lib.rs", &source), if count == 8 { vec![1] } else { vec![] });
    }
}

#[test]
fn frey_sibling_type_declared_after_impl_is_not_yet_indexed() {
    assert!(linked_lines("src/lib.rs", "impl T for X {}
struct X;").is_empty());
}
