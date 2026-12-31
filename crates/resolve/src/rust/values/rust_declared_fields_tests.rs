// codechi:test rit
//! Sibling unit tests of `rust_declared_fields`: a struct's field types are the text its own declaration writes, with
//! attributes and visibility removed and its generic parameters kept apart. A marker struct has no fields to read.

use super::{rust_declared_fields::rust_declared_fields, RustFields};
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::disk_context;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn decl(name: &str, line: u32) -> Node {
    node(
        name,
        NodeKind::Struct,
        name,
        name,
        "src/lib.rs",
        Language::Rust,
        line,
    )
}

fn fields_of(src: &str, decl: &Node) -> Option<RustFields> {
    let ctx = disk_context(&[("src/lib.rs", src.to_string())]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    rust_declared_fields(decl, cx)
}

/// Enhanced control: the attribute and `pub(crate)` are removed from the field text, `Pin<P>` keeps its wrapper, and the
/// generic parameter with its bound is kept whole.
#[test]
fn named_fields_keep_their_declared_text_without_attributes_or_visibility() {
    let src = "pub struct Holder<P: Unpin> {\n    #[doc = \"held\"]\n    pub(crate) inner: Pin<P>,\n    plain: u8,\n}\n";
    let fields = fields_of(src, &decl("Holder", 1)).expect("the struct's fields");
    assert_eq!(
        fields.named.get("inner").map(String::as_str),
        Some("Pin<P>")
    );
    assert_eq!(fields.named.get("plain").map(String::as_str), Some("u8"));
    assert_eq!(fields.named.len(), 2, "{:?}", fields.named);
    assert_eq!(fields.generics, "P: Unpin");
}

#[test]
fn tuple_fields_are_listed_in_order_without_visibility() {
    let src = "pub struct Pair(pub u8, Inner);\n";
    let fields = fields_of(src, &decl("Pair", 1)).expect("the tuple's fields");
    assert_eq!(fields.tuple, vec!["u8".to_string(), "Inner".to_string()]);
    assert!(fields.named.is_empty());
}

/// Enhanced control (marker-only decoy): `struct Marker<P>;` has no body, so it has no fields, but its parameter is
/// still its declared generic.
#[test]
fn a_marker_struct_has_no_fields_but_keeps_its_generics() {
    let src = "pub struct Marker<P>;\n";
    let fields = fields_of(src, &decl("Marker", 1)).expect("the marker's declaration");
    assert!(fields.named.is_empty());
    assert!(fields.tuple.is_empty());
    assert_eq!(fields.generics, "P");
}

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_declared_fields_unicode_window_attributes_and_multiline() {
        use ::resolve_base::context::MemoryContext;

        for (source, expected) in [
            ("struct éFoo { x: u8 }".to_string(), false),
            ("struct Fooé { x: u8 }".to_string(), false),
            (format!("{}Foo {{ x: u8 }}", " ".repeat(505)), true),
            (format!("{}Foo {{ x: u8 }}", " ".repeat(512)), false),
        ] {
            let mut ctx = MemoryContext::default();
            ctx.add_file("src/lib.rs", &source);
            let memo = RustMemo::default();
            let result = rust_declared_fields(&decl("Foo", 1), RustCx { ctx: &ctx, memo: &memo });
            assert_eq!(result.is_some(), expected, "{source:?}");
            if let Some(fields) = result {
                assert_eq!(fields.named.get("x").map(String::as_str), Some("u8"));
            }
        }
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/lib.rs", "struct Foo {\n #[outer[inner]]\n pub(crate) field:\n Vec<u8>,\n}\n");
        let memo = RustMemo::default();
        let fields = rust_declared_fields(&decl("Foo", 1), RustCx { ctx: &ctx, memo: &memo }).unwrap();
        assert_eq!(fields.named.get("field").map(String::as_str), Some("Vec<u8>"));
        assert_eq!(fields.named.len(), 1);
    }
}

#[test]
fn a_declaration_whose_name_is_not_written_at_its_line_has_no_fields() {
    let src = "struct Other {\n    x: u8,\n}\n";
    assert!(fields_of(src, &decl("Missing", 1)).is_none());
}
