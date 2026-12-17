// codechi:test zit
//! Test-only call-result and field-chain receiver controls for Go, Scala and C++ (recovery U3). Each expectation is the
//! pinned name from f2b04c92 src/extraction/tree-sitter.ts: the call-result branch of extractCall (6171-6238), the Go
//! two-hop field chain (6343-6357), the identifier receiver (6124-6130), the bare-name fallback (6430-6432) and the
//! parenthesized conversion (6475-6477). The outer call of a chain precedes the calls inside its receiver.

use super::native_fixture::Native;
use super::observe::extract_checked;
use super::recovery_u3_calls_fixture::{c_family, edges_in};
use ::shared::EdgeKind;
use ::shared::Language;

fn go_native() -> Native {
    Native {
        functions: &["function_declaration"],
        ..Native::bound("go", Language::Go)
    }
}

// Pinned (extractCall 6225-6238, Go): only a package-level factory whose inner callee is an identifier is re-encoded,
// `New().Method`; an instance chain `obj.Method().Other()` keeps the bare `Other`. Inner calls follow their outer one.
#[test]
fn recovery_u3_go_call_result_receiver_re_encodes_only_a_bare_factory() {
    let result = extract_checked(
        "src/test.go",
        "package p\nfunc f() { New().Method(); obj.Method().Other() }\n",
        &go_native(),
    );
    assert_eq!(
        edges_in(&result, "f", EdgeKind::Calls),
        ["New().Method", "New", "Other", "obj.Method"]
    );
}

// Pinned (extractCall 6124-6130 and 6343-6357, Go): an identifier receiver is kept, `fmt.Println`; a two-hop field
// chain keeps the chain, `target.conn.Exec`; a three-hop chain fails the two-hop pattern and keeps the bare `Run`.
#[test]
fn recovery_u3_go_selector_receivers_keep_one_or_two_hops_only() {
    let result = extract_checked(
        "src/test.go",
        "package p\nfunc f() { fmt.Println(); target.conn.Exec(); a.b.c.Run() }\n",
        &go_native(),
    );
    assert_eq!(
        edges_in(&result, "f", EdgeKind::Calls),
        ["fmt.Println", "target.conn.Exec", "Run"]
    );
}

// Pinned (extractCall 6475-6477): a Go type conversion `(*T)(x)` has a parenthesized callee, normalized to `T`.
#[test]
fn recovery_u3_go_parenthesized_type_conversion_names_the_type() {
    let result = extract_checked("src/test.go", "package p\nfunc f() { _ = (*T)(x) }\n", &go_native());
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["T"]);
}

// Pinned (extractCall 6235-6238, Scala): a capitalized companion-factory chain is re-encoded, `Foo.create().bar`; an
// instance chain `list.map().filter()` keeps the bare `filter`.
#[test]
fn recovery_u3_scala_call_result_receiver_re_encodes_only_a_capitalized_head() {
    let native = Native {
        functions: &["function_definition"],
        ..Native::bound("scala", Language::Scala)
    };
    let result = extract_checked(
        "src/test.scala",
        "object O { def g = { Foo.create().bar(); list.map().filter() } }",
        &native,
    );
    assert_eq!(
        edges_in(&result, "g", EdgeKind::Calls),
        ["Foo.create().bar", "Foo.create", "filter", "list.map"]
    );
}

// Pinned (extractCall 6213-6238, C/C++ re-encode any inner): `mgr.view().render()` keeps the instance chain as
// `mgr.view().render`, the inner callee's text with whitespace removed.
#[test]
fn recovery_u3_cpp_call_result_receiver_re_encodes_any_inner_callee() {
    let result = extract_checked(
        "src/test.cpp",
        "void h() { mgr.view().render(); }",
        &c_family("cpp", Language::Cpp),
    );
    assert_eq!(
        edges_in(&result, "h", EdgeKind::Calls),
        ["mgr.view().render", "mgr.view"]
    );
}
