// codechi:test rit
//! Sibling unit tests of `rust_typed_method_call`: a method on a receiver's read type. A named type answers with its own
//! method, an alias answers through the type it names, and a std wrapper's own method is no project target. An unread type
//! has no answer at all. An external alias's target is never a project namesake's method.

use super::rust_typed_method_call::rust_typed_method_call;
use ::resolve_base::context::ResolutionContext;
use crate::rust::types::rust_read_type;
use crate::rust::types::RustTypeKind;
use crate::rust::types::RustTypeRead;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Thing;\nimpl Thing {\n    pub fn get(&self) -> u8 {\n        1\n    }\n}\npub type Alias = Thing;\npub type Json = serde_json::Value;\npub struct Value;\nimpl Value {\n    pub fn run(&self) -> u8 {\n        2\n    }\n}\nfn f(x: Thing) {\n    let _last = 0;\n}\n";

fn written(text: &str) -> RustWrittenType {
    RustWrittenType {
        text: text.into(),
        file: "src/lib.rs".into(),
        at: 0,
        ..Default::default()
    }
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_named_types_own_method_is_the_answer() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let get = declared(&ctx, "src/lib.rs", "get");
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        SRC,
        "let _last",
        "get",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let read = rust_read_type(&written("Thing"), &r, cx);
    let found = rust_typed_method_call(&read, "get", &r, cx, 0)
        .flatten()
        .expect("Thing::get");
    assert_eq!(found.target_node_id, get.id);
}

/// Enhanced control (unread): a receiver whose type is unread gives no answer at all, not an absent one.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_unread_receiver_gives_no_answer() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        SRC,
        "let _last",
        "get",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let read = RustTypeRead {
        kind: RustTypeKind::Unread,
        wrappers: vec![],
        by_ref: false,
        written: written("_"),
    };
    assert!(rust_typed_method_call(&read, "get", &r, cx, 0).is_none());
}

/// Enhanced control (std wrapper): `Box`'s own `as_mut` is std's, so it has no project target, even with `Thing` inside.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_std_wrappers_own_method_is_no_project_target() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        SRC,
        "let _last",
        "as_mut",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let read = rust_read_type(&written("Box<Thing>"), &r, cx);
    assert!(matches!(
        rust_typed_method_call(&read, "as_mut", &r, cx, 0),
        Some(None)
    ));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_type_alias_answers_through_the_type_it_names() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let get = declared(&ctx, "src/lib.rs", "get");
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        SRC,
        "let _last",
        "get",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let read = rust_read_type(&written("Alias"), &r, cx);
    let found = rust_typed_method_call(&read, "get", &r, cx, 0)
        .flatten()
        .expect("the aliased type's method");
    assert_eq!(found.target_node_id, get.id);
}

/// Enhanced control (external type alias namesake): `Json` names `serde_json::Value`, so the project's `Value::run` is not
/// its method. The root manifest declares `serde_json`: the fork's `rustDependencyCrates` reads `Cargo.toml`, and an
/// undeclared root would fall back to the project's own `Value`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_external_type_alias_never_answers_with_a_project_namesakes_method() {
    let manifest = "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde_json = \"1\"\n";
    let ctx = rust_project(&[("src/lib.rs", SRC), ("Cargo.toml", manifest)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let run = declared(&ctx, "src/lib.rs", "run");
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        SRC,
        "let _last",
        "run",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let read = rust_read_type(&written("Json"), &r, cx);
    let answer = rust_typed_method_call(&read, "run", &r, cx, 0).flatten();
    assert!(answer.is_none_or(|found| found.target_node_id != run.id));
}

/// Control (custom Deref): `Other` derefs to `Item`, but a call on an `Other` reaches its own `open`, not the
/// `open` of the type it derefs to.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_custom_deref_owners_own_method_is_the_answer() {
    let src = "use std::ops::Deref;\npub struct Item;\npub struct Other;\nimpl Deref for Other {\n    type Target = Item;\n    fn deref(&self) -> &Item {\n        &Item\n    }\n}\nimpl Other {\n    pub fn open(&self) -> u8 {\n        1\n    }\n}\nimpl Item {\n    pub fn open(&self) -> u8 {\n        2\n    }\n}\nfn f(o: Other) {\n    let _last = 0;\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let other_open = ctx
        .get_nodes_in_file("src/lib.rs")
        .into_iter()
        .find(|n| n.name == "open" && n.qualified_name == "Other::open")
        .expect("Other::open is declared");
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        src,
        "let _last",
        "open",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let read = rust_read_type(&written("Other"), &r, cx);
    let found = rust_typed_method_call(&read, "open", &r, cx, 0)
        .flatten()
        .expect("Other's own open");
    assert_eq!(found.target_node_id, other_open.id);
}

const TYPED_PACKAGE: &str = "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n";
const TYPED_SHAPE: &str = "pub trait Shape {\n    fn open(&self) -> u8 {\n        1\n    }\n}\n";

/// Retry (typed derive, regression a): a typed receiver `r: Renamed`, where `Renamed` is `model::Item` and `Item` derives
/// `Shape`, takes no derive. The fork's typed path (`rustTypedReceiverCall` → `rustTypedMethodCall`) reads only
/// impls through `rustProvidedMethod` (11700–11712), then returns `null` (12005); the derive fallback is written-receiver
/// only (`matchRustWrittenReceiverCall` 26745). The literal `Renamed {}.open()` still answers (match_rust_call_tests).
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_typed_renamed_receiver_takes_no_derive_fallback() {
    let model = "use crate::shape::Shape;\n#[derive(Shape)]\npub struct Item;\n";
    let caller = "use crate::model::Item as Renamed;\nuse crate::shape::Shape;\nfn f(r: Renamed) {\n    let _last = 0;\n}\n";
    let ctx = rust_project(&[
        ("Cargo.toml", TYPED_PACKAGE),
        (
            "src/lib.rs",
            "pub mod caller;\npub mod model;\npub mod shape;\n",
        ),
        ("src/shape.rs", TYPED_SHAPE),
        ("src/model.rs", model),
        ("src/caller.rs", caller),
    ]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/caller.rs", "f");
    let r = source_ref(
        caller,
        "let _last",
        "open",
        &from.id,
        "src/caller.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let typed = RustWrittenType {
        text: "Renamed".into(),
        file: "src/caller.rs".into(),
        ..Default::default()
    };
    let read = rust_read_type(&typed, &r, cx);
    assert!(
        matches!(rust_typed_method_call(&read, "open", &r, cx, 0), Some(None)),
        "a typed receiver answered through a derive"
    );
}

const DEREF_SRC: &str = "use std::ops::Deref;\npub struct Unrelated;\nimpl Unrelated {\n    pub fn open(&self) -> u8 {\n        2\n    }\n}\npub struct Wrapper<T>(pub T);\nimpl<T> Deref for Wrapper<T> {\n    type Target = T;\n    fn deref(&self) -> &T {\n        &self.0\n    }\n}\nfn f(w: Wrapper<Unrelated>) {\n    let _last = 0;\n}\n";

/// Retry (generic Deref target, regression b): `Wrapper<Unrelated>`'s Deref target is the impl's own unbounded `T`, which
/// the fork reads as unread (`rustReadType`, 10701–10714). The fallback returns that `'unread'` unchanged (12003), so the
/// decision is open (outer `None`). The `Unrelated::open` decoy is no method of `Wrapper`, and the argument is not the target.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_a_generic_deref_target_unread_leaves_the_decision_open() {
    let ctx = rust_project(&[("src/lib.rs", DEREF_SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        DEREF_SRC,
        "let _last",
        "open",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let read = rust_read_type(&written("Wrapper<Unrelated>"), &r, cx);
    assert!(
        rust_typed_method_call(&read, "open", &r, cx, 0).is_none(),
        "an unread Deref target gave an authoritative no-target"
    );
}

/// Retry control (outside Deref target, guard): `Outer` derefs to `String`, a std type, so the fork's typed call on the
/// target is an authoritative null (`rustOutsideTypeCall` ends in `?? null`), kept as `Some(None)`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_retry_an_outside_deref_target_is_an_authoritative_no_target_control() {
    let src = "use std::ops::Deref;\npub struct Outer(pub String);\nimpl Deref for Outer {\n    type Target = String;\n    fn deref(&self) -> &String {\n        &self.0\n    }\n}\nfn f(o: Outer) {\n    let _last = 0;\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        src,
        "let _last",
        "open",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let read = rust_read_type(&written("Outer"), &r, cx);
    assert!(matches!(
        rust_typed_method_call(&read, "open", &r, cx, 0),
        Some(None)
    ));
}
