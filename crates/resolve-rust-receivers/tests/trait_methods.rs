//! Rust calls reached through the public dispatcher.

use resolve_context_memory::MemoryContext;
use resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::test_support::{declared, source_ref};
use ::resolve_base_model::types::ResolvedRef;
use ::shared_model::{EdgeKind, ReferenceKind};
use resolve_scope_data::RustMemo;
use resolve_rust_context::RustCx;
use resolve_rust_receivers::match_rust_call;
use resolve_language_api::Decision;

mod support;
use support::rust_project;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

fn target_of(result: Decision) -> Option<String> {
    match result {
        Decision::Answer(Some(ResolvedRef { target_node_id, .. })) => Some(target_node_id),
        _ => None,
    }
}

const DERIVE_LIB: &str = "pub mod caller;\npub mod model;\npub mod other;\npub mod shape;\n";

const DERIVE_PACKAGE: &str = "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n";

const DERIVE_SHAPE: &str = "pub trait Shape {\n    fn open(&self) -> u8 {\n        1\n    }\n}\n";

const DERIVED_ITEM: &str = "use crate::shape::Shape;\n#[derive(Shape)]\npub struct Item;\n";

const PLAIN_ITEM: &str = "pub struct Item;\n";

const UNRELATED_FILE: &str = "pub struct Unrelated;\n";

fn open_through_dispatcher(
    manifest: &str,
    model: &str,
    other: &str,
    caller: &str,
    literal: &str,
) -> (MemoryContext, Option<String>) {
    let ctx = rust_project(&[
        ("Cargo.toml", manifest),
        ("src/lib.rs", DERIVE_LIB),
        ("src/shape.rs", DERIVE_SHAPE),
        ("src/model.rs", model),
        ("src/other.rs", other),
        ("src/caller.rs", caller),
    ]);
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let from = declared(&ctx, "src/caller.rs", "f");
    let call = format!("{literal}.open()");
    let r = source_ref(caller, &call, "open", &from.id, "src/caller.rs", CALLS);
    let target = target_of(match_rust_call(&r, cx));
    (ctx, target)
}

#[test]
fn a_pin_receivers_blanket_self_method_answers_before_the_held_trait() {
    let lib = "pub mod io;\nuse std::pin::Pin;\npub fn vectored<T: io::AsyncWrite + ?Sized>(stream: Pin<&mut T>) -> bool {\n    stream.is_write_vectored()\n}\n";
    let io = "use std::pin::Pin;\npub trait AsyncWrite {\n    fn is_write_vectored(&self) -> bool {\n        false\n    }\n}\nimpl<P> AsyncWrite for Pin<P> {\n    fn is_write_vectored(&self) -> bool {\n        true\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", lib), ("src/io.rs", io)]);
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let vectored = declared(&ctx, "src/lib.rs", "vectored");
    let pin_impl = ctx
        .get_nodes_in_file("src/io.rs")
        .into_iter()
        .find(|n| n.name == "is_write_vectored" && n.start_line == 8)
        .expect("the Pin impl's method");
    let r = source_ref(
        lib,
        "stream.is_write_vectored()",
        "stream.is_write_vectored",
        &vectored.id,
        "src/lib.rs",
        CALLS,
    );
    assert_eq!(target_of(match_rust_call(&r, cx)), Some(pin_impl.id));
}

#[test]
fn a_pin_receiver_never_answers_an_impl_for_another_wrapper() {
    let lib = "pub mod io;\nuse std::pin::Pin;\npub fn vectored<T: io::AsyncWrite + ?Sized>(stream: Pin<&mut T>) -> bool {\n    stream.is_write_vectored()\n}\n";
    let io = "use std::pin::Pin;\nuse std::rc::Rc;\npub trait AsyncWrite {\n    fn is_write_vectored(&self) -> bool {\n        false\n    }\n}\nimpl<P> AsyncWrite for Rc<P> {\n    fn is_write_vectored(&self) -> bool {\n        true\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", lib), ("src/io.rs", io)]);
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let vectored = declared(&ctx, "src/lib.rs", "vectored");
    let rc_impl = ctx
        .get_nodes_in_file("src/io.rs")
        .into_iter()
        .find(|n| n.name == "is_write_vectored" && n.start_line == 9)
        .expect("the Rc impl's method");
    let r = source_ref(
        lib,
        "stream.is_write_vectored()",
        "stream.is_write_vectored",
        &vectored.id,
        "src/lib.rs",
        CALLS,
    );
    assert_ne!(target_of(match_rust_call(&r, cx)), Some(rc_impl.id));
}

#[test]
fn a_renamed_cross_file_owner_keeps_its_derived_provided_method() {
    let caller = "use crate::model::Item as Renamed;\nuse crate::shape::Shape;\nfn f() {\n    Renamed {}.open();\n}\n";
    let (ctx, target) = open_through_dispatcher(
        DERIVE_PACKAGE,
        DERIVED_ITEM,
        UNRELATED_FILE,
        caller,
        "Renamed {}",
    );
    assert_eq!(target, Some(declared(&ctx, "src/shape.rs", "open").id));
}

#[test]
fn a_renamed_owner_is_not_lent_a_namesakes_derive_in_another_file() {
    let caller = "use crate::model::Item as Renamed;\nuse crate::shape::Shape;\nfn f() {\n    Renamed {}.open();\n}\n";
    let (_ctx, target) = open_through_dispatcher(
        DERIVE_PACKAGE,
        PLAIN_ITEM,
        DERIVED_ITEM,
        caller,
        "Renamed {}",
    );
    assert_eq!(target, None);
}

#[test]
fn two_glob_owners_that_both_derive_give_no_answer() {
    let caller = "use crate::model::*;\nuse crate::other::*;\nuse crate::shape::Shape;\nfn f() {\n    Item {}.open();\n}\n";
    let (_ctx, target) = open_through_dispatcher(
        DERIVE_PACKAGE,
        DERIVED_ITEM,
        DERIVED_ITEM,
        caller,
        "Item {}",
    );
    assert_eq!(target, None);
}
