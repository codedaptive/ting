// codechi:test rit
//! Sibling unit tests of `rust_field_value`: `receiver.field` is read from the receiver's declared struct, with the field's
//! written text and the struct's generics. A generic field keeps its parameter name (never the argument written at the
//! use), a wrapper such as `Pin<P>` is not unwrapped, and a type no project node declares yields nothing.

use super::rust_field_value::rust_field_value;
use crate::rust::scope::rust_scopes_of;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::disk_context;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

const LIB: &str = concat!(
    "pub struct Inner;\n",
    "pub struct Holder<P> {\n",
    "    pub inner: Pin<P>,\n",
    "}\n",
    "pub struct Wrap<T> {\n",
    "    pub value: T,\n",
    "}\n",
    "pub struct Marker<P>;\n",
    "fn f(h: Holder<Box<u8>>, w: Wrap<Inner>, m: Marker<u8>) {\n",
    "    let a = h.inner;\n",
    "    let b = w.value;\n",
    "    let c = m.inner;\n",
    "}\n",
    "fn g(q: Ghost) {\n",
    "    let d = q.inner;\n",
    "}\n",
    "macro_rules! make {\n",
    "    ($n:ident) => {\n",
    "        pub struct $n { pub inner: u8 }\n",
    "    };\n",
    "}\n",
    "fn k(z: Made) {\n",
    "    let e = z.inner;\n",
    "}\n",
);

/// The written type `receiver.field` reads, at the first occurrence of `needle` in `LIB`.
fn value_of(receiver: &str, field: &str, needle: &str) -> Option<RustWrittenType> {
    let mut ctx = disk_context(&[("src/lib.rs", LIB.to_string())]);
    for (name, line) in [("Inner", 1), ("Holder", 2), ("Wrap", 5), ("Marker", 8)] {
        ctx.add_node(node(
            name,
            NodeKind::Struct,
            name,
            name,
            "src/lib.rs",
            Language::Rust,
            line,
        ));
    }
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    let at = LIB.find(needle).expect("the use is written");
    let r = uref(
        "from",
        field,
        ReferenceKind::Edge(EdgeKind::References),
        "src/lib.rs",
        Language::Rust,
        10,
    );
    rust_field_value(receiver, field, at, &scopes, &r, cx, 0)
}

#[test]
fn a_field_of_a_parameter_is_its_declared_text_in_its_declaring_file() {
    let value = value_of("h", "inner", "h.inner").expect("h.inner is declared");
    assert_eq!(value.text, "Pin<P>");
    assert_eq!(value.file, "src/lib.rs");
}

/// Enhanced control (projected pinned field): the struct's own generic `P` is what the field's text says, so the
/// generics read back as `P`.
#[test]
fn a_pinned_field_keeps_its_wrapper_and_its_struct_generics() {
    let value = value_of("h", "inner", "h.inner").expect("h.inner is declared");
    assert_eq!(value.generics.as_deref(), Some("P"));
}

/// Enhanced control (unbound generic decoy): `Wrap<Inner>` passes `Inner` for `T`, but the field is written `T` in the
/// declaration, so the field's text is `T`, never the argument.
#[test]
fn a_generic_field_keeps_its_parameter_name_and_not_the_argument_at_the_use() {
    let value = value_of("w", "value", "w.value").expect("w.value is declared");
    assert_eq!(value.text, "T");
    assert_eq!(value.generics.as_deref(), Some("T"));
}

/// Enhanced control (marker-only decoy): `Marker<P>` has no fields, so `m.inner` has no declared type to read.
#[test]
fn a_marker_struct_has_no_field_to_read() {
    assert!(value_of("m", "inner", "m.inner").is_none());
}

#[test]
fn a_field_the_struct_does_not_declare_is_none() {
    assert!(value_of("h", "missing", "h.inner").is_none());
}

/// Guard: `Ghost` has no project node, so its field has no declared type. A name is never read from elsewhere.
#[test]
fn a_receiver_type_no_project_node_declares_is_none() {
    assert!(value_of("q", "inner", "q.inner").is_none());
}

/// Guard (macro declarations): `Made` is written only as `$n` inside a `macro_rules!` body, so no struct node declares
/// it and its field has no type to read.
#[test]
fn a_struct_only_a_macro_body_writes_has_no_field_type() {
    assert!(value_of("z", "inner", "z.inner").is_none());
}
