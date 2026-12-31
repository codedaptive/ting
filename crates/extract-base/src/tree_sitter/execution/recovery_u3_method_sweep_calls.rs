// codechi:test rit
//! Test-only decision rows of the pinned extractCall (f2b04c92 src/extraction/tree-sitter.ts:5308-6527) and
//! rustReceiverChain (570-594) that the recovery_u3_calls_* and receiver-control tests reached only through
//! method-wide spans. Calls are read in emission order: the outer call of a chain precedes the calls inside its
//! receiver.

use super::native_fixture::Native;
use super::observe::extract_checked;
use super::recovery_u3_calls_fixture::{edges_in, kotlin, swift};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;

fn rust(source: &str) -> ExtractionResult {
    let native = Native {
        functions: &["function_item"],
        ..Native::bound("rust", Language::Rust)
    };
    extract_checked("src/test.rs", source, &native)
}

fn ts(source: &str) -> ExtractionResult {
    let native = Native {
        functions: &["function_declaration"],
        classes: &["class_declaration"],
        methods: &["method_definition"],
        ..Native::bound("typescript", Language::Typescript)
    };
    extract_checked("src/test.ts", source, &native)
}

// Pinned (extractCall 5606-5613): `Foo::Bar.new` instantiates the class named by the path's last segment and returns,
// so it is neither a call nor a reference to the constant path.
#[test]
fn guard_recovery_u3_ruby_namespaced_new_instantiates_the_last_segment() {
    let native = Native {
        functions: &["method"],
        calls: &["call"],
        ..Native::bound("ruby", Language::Ruby)
    };
    let result = extract_checked("src/test.rb", "def f\n  Foo::Bar.new\nend\n", &native);
    assert_eq!(edges_in(&result, "f", EdgeKind::Instantiates), ["Bar"]);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), Vec::<&str>::new());
    assert_eq!(edges_in(&result, "f", EdgeKind::References), Vec::<&str>::new());
}

// Pinned (rustReceiverChain 586-588: a field link may be a tuple index `\d+`; the `self.<field>` branch at 6146-6150
// takes field_identifier fields only): `self.0.run()` and `t.0.run()` keep the index in the chain.
#[test]
fn guard_recovery_u3_rust_tuple_index_fields_stay_in_the_receiver_chain() {
    let result = rust("fn f() { self.0.run(); t.0.run(); }");
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["self.0.run", "t.0.run"]);
}

// Pinned (rustReceiverChain 582-585 returns null for any link that is no field or call; extractCall 6171-6238 and
// 6432): `?`, `.await`, an index and a macro receiver keep the bare method name.
#[test]
fn guard_recovery_u3_rust_try_await_index_and_macro_receivers_keep_the_bare_method() {
    let result = rust("async fn f() { x?.run(); x.await.run(); a[0].run(); m!().run(); }");
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["run", "run", "run", "run"]);
}

// Pinned (rustReceiverChain 575-576 `/^[A-Za-z_]\w*$/`, ASCII only): a chain rooted at a non-ASCII name is no chain,
// so the call keeps the bare method name.
#[test]
fn guard_recovery_u3_rust_non_ascii_chain_root_keeps_the_bare_method() {
    let result = rust("fn f() { ñame.inner.run(); }");
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["run"]);
}

// Pinned (rustReceiverChain 580-584: a call whose callee is a bare identifier is no chain link; extractCall 6228 Rust
// re-encodes only a scoped_identifier inner callee): `make().bar()` keeps `bar`, `Foo::new().bar()` keeps its factory.
#[test]
fn guard_recovery_u3_rust_call_result_re_encodes_only_an_associated_function() {
    let result = rust("fn f() { make().bar(); Foo::new().bar(); }");
    assert_eq!(
        edges_in(&result, "f", EdgeKind::Calls),
        ["bar", "make", "Foo::new().bar", "Foo::new"]
    );
}

// Pinned (extractCall 5897-5909): a PHP receiver chain through `$this` keeps its text with the leading `$` dropped; only
// the whole receiver `this` is a skip receiver.
#[test]
fn guard_recovery_u3_php_this_property_chain_keeps_the_receiver_text() {
    let native = Native {
        functions: &["function_definition"],
        calls: &["member_call_expression"],
        ..Native::bound("php", Language::Php)
    };
    let result = extract_checked("src/test.php", "<?php\nfunction f() { $this->repo->find(); }\n", &native);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["this->repo.find"]);
}

// Pinned (extractCall 5888-5899): only a field access on `this` is unwrapped to its field; one on `super` keeps the
// whole receiver text.
#[test]
fn guard_recovery_u3_java_super_field_receiver_keeps_its_text() {
    let native = Native {
        classes: &["class_declaration"],
        methods: &["method_declaration"],
        calls: &["method_invocation"],
        ..Native::bound("java", Language::Java)
    };
    let result = extract_checked("src/C.java", "class C { void f() { super.items.clear(); } }\n", &native);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["super.items.clear"]);
}

// Pinned (extractCall 6124-6130 identifier receivers only, 6358-6372 Kotlin chains need a navigation_expression
// receiver, 6432): a Kotlin `this.foo()` receiver is a this_expression and keeps the bare method name.
#[test]
fn guard_recovery_u3_kotlin_this_receiver_keeps_the_bare_method() {
    let result = extract_checked("src/test.kt", "fun f() { this.foo() }", &kotlin());
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["foo"]);
}

// Pinned (extractCall 6124-6130 identifier receivers only, 6239-6250 Swift type paths need a navigation_expression
// receiver, 6432): a Swift `self.foo()` receiver is a self_expression and keeps the bare method name.
#[test]
fn guard_recovery_u3_swift_self_receiver_keeps_the_bare_method() {
    let result = extract_checked("src/test.swift", "func f() { self.foo() }\n", &swift());
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["foo"]);
}

// Pinned (extractCall 6386-6402): a constructor receiver of `this.constructor` or `this` is an instance of the
// enclosing class and keeps the bare method name; a constructor that is no name or member chain (`new (f())()`) emits
// nothing, while its inner call `f()` is its own reference.
#[test]
fn guard_recovery_u3_ts_this_and_unnamed_constructor_receivers() {
    let result = ts(
        "class C { copy() { new this.constructor().copy(this); } static make() { new this().init(); new (f())().m(); } }",
    );
    assert_eq!(edges_in(&result, "copy", EdgeKind::Calls), ["copy"]);
    assert_eq!(edges_in(&result, "make", EdgeKind::Calls), ["init", "f"]);
}

// Pinned (extractCall 6316-6342: an inner callee that is no name or member chain emits nothing; tsJsCalleeName 694-705
// for the inner calls): `arr[0]().run()` emits nothing at all, and `(await x)().go()` emits only its inner call, whose
// parenthesized await peels to `x`.
#[test]
fn guard_recovery_u3_ts_unnameable_call_result_receivers_emit_no_outer_call() {
    let result = ts("async function f() { arr[0]().run(); (await x)().go(); }");
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["x"]);
}

// Pinned (rustReceiverChain 586-587: a CALL link must be a word name; extractCall 6228 re-encodes only a
// scoped_identifier inner callee; the `self` branch 6131-6140 for the inner call): `self.0().run()` keeps the bare
// `run`, and the inner call is `self.0`.
#[test]
fn guard_recovery_u3_rust_call_on_a_tuple_index_is_no_chain_link() {
    let result = rust("fn f() { self.0().run(); }");
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["run", "self.0"]);
}
