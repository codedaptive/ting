// codechi:test rit
//! Test-only Java explicit-receiver call controls (recovery U3). Each expectation is the pinned name from f2b04c92
//! src/extraction/tree-sitter.ts: the method_invocation branch of extractCall (5821-5910) and, for a call with no
//! receiver, the generic callee fallback (5998, 6466). Calls are read in emission order: the outer call of a chain
//! precedes the calls inside its receiver.

use super::native_fixture::Native;
use super::observe::extract_checked;
use super::recovery_u3_calls_fixture::edges_in;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;

fn java(source: &str) -> ExtractionResult {
    let native = Native {
        classes: &["class_declaration"],
        methods: &["method_declaration"],
        calls: &["method_invocation"],
        ..Native::bound("java", Language::Java)
    };
    extract_checked("src/C.java", source, &native)
}

// Pinned (extractCall 5868-5885): a static-factory chain encodes `<inner-receiver>.<inner-method>().<method>` with the
// factory's arguments dropped; the inner call is its own reference, `Foo.getInstance`.
#[test]
fn recovery_u3_java_static_factory_chain_encodes_the_factory_call() {
    let result = java("class C { void f() { Foo.getInstance().bar(); Foo.create(cfg).bar(); } }");
    assert_eq!(
        edges_in(&result, "f", EdgeKind::Calls),
        ["Foo.getInstance().bar", "Foo.getInstance", "Foo.create().bar", "Foo.create"]
    );
}

// Pinned (extractCall 5874-5876 and 5888-5899): a call receiver with no object of its own, `make()`, is not a factory
// chain, so the receiver keeps its text, `make().bar`; the inner `make()` has no object and names `make` through the
// generic callee fallback.
#[test]
fn recovery_u3_java_receiverless_call_receiver_keeps_its_text() {
    let result = java("class C { void f() { make().bar(); } }");
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["make().bar", "make"]);
}

// Pinned (extractCall 5888-5899): `this.userbo.toLogin2()` takes the field after `this.` as the receiver; a field
// access not on `this` keeps its full text, `a.b.c`.
#[test]
fn recovery_u3_java_this_field_receiver_is_the_field_name() {
    let result = java("class C { void f() { this.userbo.toLogin2(); a.b.c(); } }");
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["userbo.toLogin2", "a.b.c"]);
}

// Pinned (extractCall 5902-5909, SKIP_RECEIVERS): `this` and `super` receivers collapse to the bare method, an
// identifier receiver is kept, and a call with no receiver names the method.
#[test]
fn recovery_u3_java_skip_receivers_collapse_and_named_receivers_are_kept() {
    let result = java("class C { void f() { this.run(); super.go(); obj.m(); helper(); } }");
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["run", "go", "obj.m", "helper"]);
}
