// codechi:test zit
//! Sibling tests for `member_call_name` (f2b04c92 tree-sitter.ts:6067-6132) on each language's native parse.

use super::member_call_name;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::shared::Language;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str, source: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &source[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text, source))
}

/// The name of the call of `kind` written as `call`: its `function` field, or the first named child for the
/// grammars (Kotlin, Swift) that give the callee no field.
fn name_of(grammar: &str, language: Language, source: &str, kind: &str, call: &str) -> String {
    let mut name = None;
    with_syntax(grammar, source, |root| {
        let node = find_text(root, kind, call, source).expect("the fixture writes the call");
        let func = node
            .child_by_field_name("function")
            .or_else(|| node.named_child(0))
            .expect("the call has a callee");
        name = Some(member_call_name(func, &WalkSource::utf8(source), language));
    });
    name.expect("the fixture parsed")
}

// tree-sitter.ts:6124-6127: a plain-name receiver qualifies the method.
#[test]
fn a_named_receiver_qualifies_the_method() {
    let name = name_of("javascript", Language::Javascript, "obj.method();", "call_expression", "obj.method()");
    assert_eq!(name, "obj.method");
}

// tree-sitter.ts:6121, 6124-6130: `this`, `self` and `cls` add nothing to the name.
#[test]
fn a_self_receiver_adds_nothing() {
    let js = name_of("javascript", Language::Javascript, "this.method();", "call_expression", "this.method()");
    assert_eq!(js, "method");
    let source = "self.m()\ncls.n()\n";
    assert_eq!(name_of("python", Language::Python, source, "call", "self.m()"), "m");
    assert_eq!(name_of("python", Language::Python, source, "call", "cls.n()"), "n");
}

// tree-sitter.ts:6118-6120 (#1230): a literal receiver calls a builtin of the literal's type and emits nothing.
#[test]
fn a_literal_receiver_emits_nothing() {
    let python = name_of("python", Language::Python, "\", \".join(x)\n", "call", "\", \".join(x)");
    assert_eq!(python, "");
    let source = "[].concat(x); \"x\".toUpperCase();";
    let array = name_of("javascript", Language::Javascript, source, "call_expression", "[].concat(x)");
    assert_eq!(array, "");
    let string = name_of("javascript", Language::Javascript, source, "call_expression", "\"x\".toUpperCase()");
    assert_eq!(string, "");
}

// tree-sitter.ts:6104-6105 (peelTsJsReceiver): `(x).m()`, `x!.m()` and `(x as T).m()` call `m` on `x`.
#[test]
fn a_ts_wrapper_around_the_receiver_is_looked_through() {
    let source = "(x).m(); x!.m(); (x as T).m();";
    for call in ["(x).m()", "x!.m()", "(x as T).m()"] {
        assert_eq!(name_of("typescript", Language::Typescript, source, "call_expression", call), "x.m", "{call}");
    }
}

// tree-sitter.ts:6078, 6094-6098: Go's `selector_expression` names its method by `field`, its receiver by
// `operand`.
#[test]
fn a_go_selector_names_the_field_on_its_operand() {
    let source = "package x\nfunc f() { pkg.Func() }\n";
    assert_eq!(name_of("go", Language::Go, source, "call_expression", "pkg.Func()"), "pkg.Func");
}

// tree-sitter.ts:6079-6087, 6121: Kotlin's method name is the `simple_identifier` in the `navigation_suffix`;
// `self` adds nothing.
#[test]
fn a_kotlin_navigation_suffix_names_the_method() {
    let source = "fun f() { foo.bar(); self.x() }\n";
    assert_eq!(name_of("kotlin", Language::Kotlin, source, "call_expression", "foo.bar()"), "foo.bar");
    assert_eq!(name_of("kotlin", Language::Kotlin, source, "call_expression", "self.x()"), "x");
}

// e338c283 tree-sitter.ts:557-565 (peelSwiftCallWrappers), 6277 (on the callee): `!store.contains(x)` parses as
// `(!store.contains)(x)`; the prefix operator is no part of the callee.
#[test]
fn a_swift_prefix_operator_on_the_callee_is_looked_through() {
    let source = "func f() {\n    let a = !store.contains(x)\n    foo.bar()\n}\n";
    let peeled = name_of("swift", Language::Swift, source, "call_expression", "!store.contains(x)");
    assert_eq!(peeled, "store.contains");
    assert_eq!(name_of("swift", Language::Swift, source, "call_expression", "foo.bar()"), "foo.bar");
}

// tree-sitter.ts:6073, 6078, 6094-6098: C++ `ptr->method()` is a `field_expression` whose receiver is its `argument`.
#[test]
fn a_cpp_arrow_call_names_the_field_on_its_argument() {
    let source = "void f() { ptr->method(); }";
    assert_eq!(name_of("cpp", Language::Cpp, source, "call_expression", "ptr->method()"), "ptr.method");
}

// tree-sitter.ts:6131-6168: a receiver that is not a plain name goes to the language's receiver rules; a Rust field
// chain on `self` keeps the chain.
#[test]
fn a_receiver_that_is_no_plain_name_keeps_the_language_chain() {
    let source = "fn f() { self.services.store.put(); }";
    let name = name_of("rust", Language::Rust, source, "call_expression", "self.services.store.put()");
    assert_eq!(name, "self.services.store.put");
}
