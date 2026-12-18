// codechi:test rit
//! Sibling unit tests of `rust_method_return`: a method call's value is the return type of the method the receiver's type
//! selects, unwrapped as the call writes. Awaiting the sync `get` returning `Inner` gives no type; a bare async call
//! also gives no type here. Awaiting the async method gives its output.

use super::rust_method_return::rust_method_return;
use crate::rust::scope::rust_scopes_of;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Inner;\npub struct Thing { pub x: u8 }\nimpl Thing {\n    pub fn get(&self) -> Inner {\n        Inner\n    }\n    pub fn maybe(&self) -> Option<Inner> {\n        None\n    }\n    pub async fn later(&self) -> Inner {\n        Inner\n    }\n}\nfn f(x: Thing) {\n    let _last = 0;\n}\n";

/// The value type of `receiver.method()` with `unwraps` `?`s, `awaits` `.await`s, at the body's `let _last`.
fn value_of(receiver: &str, method: &str, unwraps: usize, awaits: usize) -> Option<String> {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    let at = SRC.find("let _last").expect("the body is written");
    let r: UnresolvedRef = source_ref(
        SRC,
        "let _last",
        method,
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    rust_method_return(
        receiver, method, None, unwraps, awaits, at, &scopes, &r, cx, 0,
    )
    .map(|w| w.text)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_method_gives_the_return_type_it_writes() {
    assert_eq!(value_of("x", "get", 0, 0).as_deref(), Some("Inner"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_try_on_a_method_option_gives_its_payload() {
    assert_eq!(value_of("x", "maybe", 1, 0).as_deref(), Some("Inner"));
}

/// Enhanced control (await on a sync method): `get` returns `Inner`, not a future, so `.await` has no value type.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn awaiting_a_non_async_method_has_no_value() {
    assert_eq!(value_of("x", "get", 0, 1), None);
}

/// Enhanced control (async without await): an async method's call is a future, not its output.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_async_method_without_await_has_no_value() {
    assert_eq!(value_of("x", "later", 0, 0), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn awaiting_an_async_method_gives_its_output() {
    assert_eq!(value_of("x", "later", 0, 1).as_deref(), Some("Inner"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_method_no_type_declares_has_no_value() {
    assert_eq!(value_of("x", "nothing", 0, 0), None);
}
