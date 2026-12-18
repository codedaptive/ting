// codechi:test rit
//! Sibling unit tests of `match_rust_call`: the dispatcher that gives a Rust call its exclusive answer. A reference that is no
//! Rust call has none, and a self call answers the caller's own method. An external type alias namesake (`J::from`), a
//! `Pin` receiver whose blanket `&self` method answers before the held trait, an unread shadowing binding and derived
//! provided methods go through the dispatcher; an outside trait's alias path (`W::flush`) and a multi-segment type path
//! are left to the shared strategies.

use super::match_rust_call::match_rust_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::rust::receivers::match_rust_typed_receiver_call;
use crate::rust::types::RustCallResult;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::ResolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

/// The target node id of an answer that names one project node.
fn target_of(result: RustCallResult) -> Option<String> {
    match result {
        RustCallResult::Answer(Some(ResolvedRef { target_node_id, .. })) => Some(target_node_id),
        _ => None,
    }
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_reference_that_is_no_call_is_not_applicable() {
    let src = "pub struct Thing;\nfn f() {\n    let _ = Thing;\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        src,
        "Thing;\n}",
        "Thing",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::References),
    );
    assert!(matches!(
        match_rust_call(&r, cx),
        RustCallResult::NotApplicable
    ));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_swift_call_is_not_a_rust_call() {
    let src = "pub struct Thing;\nfn f() {\n    let _ = Thing::run();\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let mut r = source_ref(
        src,
        "Thing::run",
        "Thing::run",
        &from.id,
        "src/lib.rs",
        CALLS,
    );
    r.language = Language::Swift;
    assert!(matches!(
        match_rust_call(&r, cx),
        RustCallResult::NotApplicable
    ));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_self_call_answers_the_callers_own_method() {
    let src = "pub struct Thing;\nimpl Thing {\n    pub fn get(&self) -> u8 {\n        1\n    }\n    pub fn run(&self) -> u8 {\n        self.get()\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let run = declared(&ctx, "src/lib.rs", "run");
    let get = declared(&ctx, "src/lib.rs", "get");
    let r = source_ref(src, "self.get()", "self.get", &run.id, "src/lib.rs", CALLS);
    assert_eq!(target_of(match_rust_call(&r, cx)), Some(get.id));
}

/// A `heap` bound twice: `let heap= TopKHeap::new();` (line 10, the spelling fork name-matcher.ts:20264 reads), then
/// `let heap = spare();` (line 11). `spare` is declared nowhere, so the later binding's initializer is unread: the
/// call sees that binding, and the reader answers its line (`Unread`), never the earlier type.
const SHADOW: &str = "pub struct TopKHeap;\nimpl TopKHeap {\n    pub fn new() -> Self { TopKHeap }\n}\npub struct Widget;\nimpl Widget {\n    pub fn frobnicate(&self) {}\n}\npub fn caller() {\n    let heap= TopKHeap::new();\n    let heap = spare();\n    heap.frobnicate();\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_an_unread_shadow_gives_its_binding_line_through_the_typed_reader() {
    let ctx = rust_project(&[("src/lib.rs", SHADOW)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let caller = declared(&ctx, "src/lib.rs", "caller");
    let r = source_ref(
        SHADOW,
        "heap.frobnicate()",
        "heap.frobnicate",
        &caller.id,
        "src/lib.rs",
        CALLS,
    );
    let result = match_rust_typed_receiver_call("heap", "frobnicate", &r, cx);
    assert!(matches!(result, RustCallResult::Unread(11)), "{result:?}");
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_an_unread_shadow_gives_its_binding_line_through_the_dispatcher() {
    let ctx = rust_project(&[("src/lib.rs", SHADOW)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let caller = declared(&ctx, "src/lib.rs", "caller");
    let r = source_ref(
        SHADOW,
        "heap.frobnicate()",
        "heap.frobnicate",
        &caller.id,
        "src/lib.rs",
        CALLS,
    );
    let result = match_rust_call(&r, cx);
    assert!(matches!(result, RustCallResult::Unread(11)), "{result:?}");
}

/// The known-return control: `spare()` returns `Widget`, so the binding's type is authoritative and answers its method.
const KNOWN_RETURN: &str = "pub struct Widget;\nimpl Widget {\n    pub fn frobnicate(&self) {}\n}\npub fn spare() -> Widget { Widget }\npub fn caller() {\n    let heap = spare();\n    heap.frobnicate();\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_known_return_binding_answers_its_types_method_authoritatively() {
    let ctx = rust_project(&[("src/lib.rs", KNOWN_RETURN)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let caller = declared(&ctx, "src/lib.rs", "caller");
    let frobnicate = declared(&ctx, "src/lib.rs", "frobnicate");
    let r = source_ref(
        KNOWN_RETURN,
        "heap.frobnicate()",
        "heap.frobnicate",
        &caller.id,
        "src/lib.rs",
        CALLS,
    );
    let result = match_rust_typed_receiver_call("heap", "frobnicate", &r, cx);
    assert_eq!(target_of(result), Some(frobnicate.id));
}

/// Guard (external type alias namesake): `J::from` under `use serde_json::Value as J;` is std's, never the project's
/// `Value::from` (the fork's `J::from(i)`, expected no project method).
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_external_type_alias_path_is_never_the_project_namesakes_function() {
    let src = "use serde_json::Value as J;\npub struct Value;\nimpl Value {\n    pub fn from(x: u8) -> Value {\n        Value\n    }\n}\nfn f() {\n    let _ = J::from(1u8);\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let f = declared(&ctx, "src/lib.rs", "f");
    let project_from = declared(&ctx, "src/lib.rs", "from");
    let r = source_ref(src, "J::from(1u8)", "J::from", &f.id, "src/lib.rs", CALLS);
    assert_ne!(target_of(match_rust_call(&r, cx)), Some(project_from.id));
}

/// Enhanced contract (blanket `&self` before the held trait): `io.is_write_vectored()` on a `Pin<&mut T>` answers `Pin`'s
/// own blanket impl (the fork's `Pin::is_write_vectored`, `src/io.rs` line 6), before the trait `T` is bound to.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_pin_receivers_blanket_self_method_answers_before_the_held_trait() {
    let lib = "pub mod io;\nuse std::pin::Pin;\npub fn vectored<T: io::AsyncWrite + ?Sized>(stream: Pin<&mut T>) -> bool {\n    stream.is_write_vectored()\n}\n";
    let io = "use std::pin::Pin;\npub trait AsyncWrite {\n    fn is_write_vectored(&self) -> bool {\n        false\n    }\n}\nimpl<P> AsyncWrite for Pin<P> {\n    fn is_write_vectored(&self) -> bool {\n        true\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", lib), ("src/io.rs", io)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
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

/// Control (inapplicable wrapper): an impl for `Rc` is not `Pin`'s, so a `Pin` receiver never answers it.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_pin_receiver_never_answers_an_impl_for_another_wrapper() {
    let lib = "pub mod io;\nuse std::pin::Pin;\npub fn vectored<T: io::AsyncWrite + ?Sized>(stream: Pin<&mut T>) -> bool {\n    stream.is_write_vectored()\n}\n";
    let io = "use std::pin::Pin;\nuse std::rc::Rc;\npub trait AsyncWrite {\n    fn is_write_vectored(&self) -> bool {\n        false\n    }\n}\nimpl<P> AsyncWrite for Rc<P> {\n    fn is_write_vectored(&self) -> bool {\n        true\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", lib), ("src/io.rs", io)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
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

const DERIVE_LIB: &str = "pub mod caller;\npub mod model;\npub mod other;\npub mod shape;\n";
const DERIVE_PACKAGE: &str = "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n";
const DERIVE_DEP: &str =
    "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n\n[dependencies]\nother_crate = \"1\"\n";
const DERIVE_SHAPE: &str = "pub trait Shape {\n    fn open(&self) -> u8 {\n        1\n    }\n}\n";
const DERIVED_ITEM: &str = "use crate::shape::Shape;\n#[derive(Shape)]\npub struct Item;\n";
const PLAIN_ITEM: &str = "pub struct Item;\n";
const UNRELATED_FILE: &str = "pub struct Unrelated;\n";

/// The dispatcher's answer for the struct literal call `literal.open()` in `src/caller.rs`, of a fixture project whose
/// root manifest is `manifest` and whose `model.rs` and `other.rs` are given, with the context that holds them. The call
/// is written with a struct literal receiver: the fork's derive fallback is on the written-receiver path only (26745).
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
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/caller.rs", "f");
    let call = format!("{literal}.open()");
    let r = source_ref(caller, &call, "open", &from.id, "src/caller.rs", CALLS);
    let target = target_of(match_rust_call(&r, cx));
    (ctx, target)
}

/// Retry (B2, cross-file rename, literal receiver): `Renamed {}` is `model::Item` through a `use … as`, which derives
/// `Shape`, so `Renamed {}.open()` answers `Shape::open`. The fork's derive fallback reads the selected owner's own
/// derives (26745, 26761–26794); the alias name alone does not select a derive.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_renamed_cross_file_owner_keeps_its_derived_provided_method() {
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

/// Retry control (same name): `Item` imported under its own name answers `Shape::open` through the same derive.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_same_named_cross_file_owner_keeps_its_derived_provided_method_control() {
    let caller =
        "use crate::model::Item;\nuse crate::shape::Shape;\nfn f() {\n    Item {}.open();\n}\n";
    let (ctx, target) = open_through_dispatcher(
        DERIVE_PACKAGE,
        DERIVED_ITEM,
        UNRELATED_FILE,
        caller,
        "Item {}",
    );
    assert_eq!(target, Some(declared(&ctx, "src/shape.rs", "open").id));
}

/// Retry negative (other-file namesake): the caller's `Renamed` is `model::Item`, which has no derive; `other::Item`'s
/// derive is not lent to it.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_renamed_owner_is_not_lent_a_namesakes_derive_in_another_file() {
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

/// Retry negative (plain struct after a derived one): `A` derives `Shape`, the plain `B` written after it does not.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_plain_struct_after_a_derived_one_answers_nothing() {
    let model = "use crate::shape::Shape;\n#[derive(Shape)]\npub struct A;\npub struct B;\n";
    let caller = "use crate::model::B;\nuse crate::shape::Shape;\nfn f() {\n    B {}.open();\n}\n";
    let (_ctx, target) =
        open_through_dispatcher(DERIVE_PACKAGE, model, UNRELATED_FILE, caller, "B {}");
    assert_eq!(target, None);
}

/// Retry negative (outside owner): `Renamed` is `other_crate::Item`, a declared dependency's, so the project's derived
/// `model::Item` is not its owner and nothing in the project answers.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_an_outside_renamed_owner_takes_no_projects_derive() {
    let caller = "use other_crate::Item as Renamed;\nuse crate::shape::Shape;\nfn f() {\n    Renamed {}.open();\n}\n";
    let (_ctx, target) = open_through_dispatcher(
        DERIVE_DEP,
        DERIVED_ITEM,
        UNRELATED_FILE,
        caller,
        "Renamed {}",
    );
    assert_eq!(target, None);
}

/// Retry negative (ambiguous owners): two `Item`s in different files both derive `Shape` and a glob names both; the fork
/// leaves the name unread, since its derived lookup needs exactly one owner, so no answer.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_two_glob_owners_that_both_derive_give_no_answer() {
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

/// One impl of the aliased outside trait (the fork's 'keeps' crate, rust-written-receivers.test.ts:376).
const ONE_FLUSH: &str = "use std::io::Write as W;\npub struct Sink;\nimpl std::io::Write for Sink {\n    fn flush(&mut self) -> std::io::Result<()> {\n        Ok(())\n    }\n}\nfn drain(o: &mut u8) {\n    let _ = W::flush(o);\n}\n";
/// Two impls of the aliased outside trait; the first argument is `Other`'s.
const TWO_FLUSH: &str = "use std::io::Write as W;\npub struct Sink;\npub struct Other;\nimpl std::io::Write for Sink {\n    fn flush(&mut self) -> std::io::Result<()> {\n        Ok(())\n    }\n}\nimpl std::io::Write for Other {\n    fn flush(&mut self) -> std::io::Result<()> {\n        Ok(())\n    }\n}\nfn drain(o: &mut Other) {\n    let _ = W::flush(o);\n}\n";
/// An alias with a lowercase letter, which the fork reads as an outside type (name-matcher.ts:31752).
const LOWER_ALIAS: &str = "use std::io::Write as IoW;\npub struct Sink;\nimpl std::io::Write for Sink {\n    fn flush(&mut self) -> std::io::Result<()> {\n        Ok(())\n    }\n}\nfn drain(s: &mut Sink) {\n    let _ = IoW::flush(s);\n}\n";
const TYPE_PATH_LIB: &str = "pub mod util;\npub fn drain() {\n    crate::util::Thing::make();\n    crate::util::Thing::missing();\n}\n";
const TYPE_PATH_UTIL: &str = "pub struct Thing;\nimpl Thing {\n    pub fn make() -> Thing {\n        Thing\n    }\n}\n";

/// The fork has no Rust-exclusive matcher for an outside trait's alias path or a multi-segment type path: the
/// dispatcher leaves them to the shared strategies (an alias's call to `matchMethodCall`, name-matcher.ts:25211-25225
/// and :25438-25540; a type path to the import step, `resolveRustPathReference`, then name matching). Whatever the
/// first argument and however many impls, and whether the type declares the method or not, the answer is not here.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn outside_trait_alias_and_type_paths_are_left_to_the_shared_strategies() {
    let util = ("src/util.rs", TYPE_PATH_UTIL);
    let rows: [(&str, &[(&str, &str)], &str, &str); 5] = [
        ("one impl, first argument of no impl's type", &[("src/lib.rs", ONE_FLUSH)], "W::flush(o)", "W::flush"),
        ("two impls", &[("src/lib.rs", TWO_FLUSH)], "W::flush(o)", "W::flush"),
        ("lowercase alias", &[("src/lib.rs", LOWER_ALIAS)], "IoW::flush(s)", "IoW::flush"),
        (
            "type path, declared method",
            &[("src/lib.rs", TYPE_PATH_LIB), util],
            "crate::util::Thing::make()",
            "crate::util::Thing::make",
        ),
        (
            "type path, undeclared method",
            &[("src/lib.rs", TYPE_PATH_LIB), util],
            "crate::util::Thing::missing()",
            "crate::util::Thing::missing",
        ),
    ];
    let mut wrong = Vec::new();
    for (row, files, at, name) in rows {
        let ctx = rust_project(files);
        let memo = RustMemo::default();
        let cx = RustCx {
            ctx: &ctx,
            memo: &memo,
        };
        let drain = declared(&ctx, "src/lib.rs", "drain");
        let src = files[0].1;
        let r = source_ref(src, at, name, &drain.id, "src/lib.rs", CALLS);
        let result = match_rust_call(&r, cx);
        if !matches!(result, RustCallResult::NotApplicable) {
            wrong.push(format!("{row}: {result:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
