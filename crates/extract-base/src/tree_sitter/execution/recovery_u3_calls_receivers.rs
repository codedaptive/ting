// codechi:test zit
//! Test-only native receiver controls for the generic call port (recovery U3): C, C++, PHP, Ruby, Python and C#.
//! Each expectation is the pinned name from f2b04c92 src/extraction/tree-sitter.ts: extractCall (5308-6527).
//! Calls are read in emission order: the outer call of a chain precedes the calls inside its receiver.

use super::native_fixture::Native;
use super::observe::extract_checked;
use super::recovery_u3_calls_fixture::{c_family, edges_in};
use crate::tree_sitter::extract_tree_sitter;
use ::shared::EdgeKind;
use ::shared::Language;

// Pinned (extractCall 6124-6126, identifier receiver): `p->send(x)` in C is a field_expression whose argument is
// the identifier `p`, so the callee is `p.send`.
#[test]
fn recovery_u3_c_identifier_receiver_keeps_the_receiver_name() {
    let native = c_family("c", Language::C);
    let result = extract_checked("src/test.c", "void f(void) { p->send(x); }", &native);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["p.send"]);
}

// Pinned (extractCall 6171-6181, C receiver that is a call_expression): `open_session()->run()` re-encodes the inner
// callee as `open_session().run`; the inner call is then visited on its own, after the outer one.
#[test]
fn recovery_u3_c_call_result_receiver_encodes_the_inner_callee() {
    let native = c_family("c", Language::C);
    let result = extract_checked("src/test.c", "void f(void) { open_session()->run(); }", &native);
    assert_eq!(
        edges_in(&result, "f", EdgeKind::Calls),
        ["open_session().run", "open_session"]
    );
}

// Pinned (extractCall 6475-6477, the conversion pattern `^\(\s*\*?\s*([A-Za-z_][\w.]*)\s*\)$`): a parenthesized
// callee `(handler)(1)` and a dereferenced pointer callee `(*fp)(2)` name the identifier inside the parentheses.
#[test]
fn recovery_u3_c_parenthesized_callee_names_the_inner_identifier() {
    let native = c_family("c", Language::C);
    let result = extract_checked("src/test.c", "void f(void) { (handler)(1); (*fp)(2); }", &native);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["handler", "fp"]);
}

// Pinned (extractCall 6488-6493): a templated callee loses its template arguments, `make<int>` -> `make`, and a
// qualified one keeps its scope, `ns::fn<T>` -> `ns::fn`.
#[test]
fn recovery_u3_cpp_template_callees_drop_their_template_arguments() {
    let native = c_family("cpp", Language::Cpp);
    let result = extract_checked("src/test.cpp", "void f() { make<int>(1); ns::fn<T>(2); }", &native);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["make", "ns::fn"]);
}

// Pinned (extractCall 6033-6068): a C++ explicit operator call keeps a simple receiver, with a symbolic name written
// compact. A receiver that is not a plain chain, `(*p)`, emits nothing. tree-sitter-cpp leaves an ERROR node here,
// so the fixture is read without the parse check.
#[test]
fn recovery_u3_cpp_operator_callees_keep_a_plain_receiver_and_drop_a_dereferenced_one() {
    let native = c_family("cpp", Language::Cpp);
    let result = extract_tree_sitter(
        "src/test.cpp",
        "void f(A a, A *p) { a.operator+(p); p->operator-(a); (*p).operator+(a); }",
        &native,
    );
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["a.operator+", "p.operator-"]);
}

// Pinned (extractCall 5900, PHP): the `$` prefix of a variable receiver is stripped, so `$obj->send(1)` is `obj.send`.
#[test]
fn recovery_u3_php_variable_receiver_drops_the_dollar_sign() {
    let native = Native {
        functions: &["function_definition"],
        calls: &["function_call_expression", "member_call_expression", "scoped_call_expression"],
        ..Native::new("php", Language::Php)
    };
    let result = extract_checked("src/test.php", "<?php function f() { $obj->send(1); }", &native);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["obj.send"]);
}

// Pinned (extractCall 5840-5843, PHP static-factory chain): `Cls::make('x')->go()` encodes the factory as
// `Cls::make().go`. The inner static call is visited on its own and names `Cls.make`.
#[test]
fn recovery_u3_php_static_factory_chain_encodes_the_factory_scope() {
    let native = Native {
        functions: &["function_definition"],
        calls: &["function_call_expression", "member_call_expression", "scoped_call_expression"],
        ..Native::new("php", Language::Php)
    };
    let result = extract_checked("src/test.php", "<?php function f() { Cls::make('x')->go(); }", &native);
    assert_eq!(
        edges_in(&result, "f", EdgeKind::Calls),
        ["Cls::make().go", "Cls.make"]
    );
}

// Pinned (extractCall 5905, PHP): a class-name scope that is not self/parent/static keeps the qualified name.
#[test]
fn recovery_u3_php_class_name_scope_keeps_the_class_on_the_callee() {
    let native = Native {
        functions: &["function_definition"],
        calls: &["function_call_expression", "member_call_expression", "scoped_call_expression"],
        ..Native::new("php", Language::Php)
    };
    let result = extract_checked("src/test.php", "<?php function f() { Foo::bar(); }", &native);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["Foo.bar"]);
}

// Pinned (extractCall 5905, SKIP_RECEIVERS self/this/cls/super/parent/static): these receivers collapse to the bare
// method name.
#[test]
fn recovery_u3_php_self_parent_static_and_this_receivers_collapse_to_the_bare_method() {
    let native = Native {
        classes: &["class_declaration"],
        methods: &["method_declaration"],
        calls: &["function_call_expression", "member_call_expression", "scoped_call_expression"],
        ..Native::new("php", Language::Php)
    };
    let result = extract_checked(
        "src/test.php",
        "<?php class C { function f() { $this->a(); self::b(); parent::c(); static::d(); } }",
        &native,
    );
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["a", "b", "c", "d"]);
}

// Pinned (extractCall 5591-5619, Ruby): a receiver-less call is the bare method, `self` and `super` receivers are
// bare, and any other receiver is `receiver.method`.
#[test]
fn recovery_u3_ruby_receiver_and_bare_calls_name_the_method() {
    let native = Native {
        functions: &["method"],
        calls: &["call", "method_call"],
        ..Native::new("ruby", Language::Ruby)
    };
    let result = extract_checked(
        "src/test.rb",
        "def f\n  obj.send(1)\n  bare(2)\n  self.run\n  super.go\nend\n",
        &native,
    );
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["obj.send", "bare", "run", "go"]);
}

// Pinned (extractCall 5606-5631, Ruby): `Foo.new` is an instantiation and emits no call; a namespaced constant
// receiver names the class and also references it; a lowercase receiver keeps `receiver.new` as a call.
#[test]
fn recovery_u3_ruby_new_instantiates_the_class_and_a_constant_receiver_references_it() {
    let native = Native {
        functions: &["method"],
        calls: &["call", "method_call"],
        ..Native::new("ruby", Language::Ruby)
    };
    let result = extract_checked(
        "src/test.rb",
        "def f\n  Foo.new\n  Billing::ChargeCard.call\n  foo.new\nend\n",
        &native,
    );
    assert_eq!(edges_in(&result, "f", EdgeKind::Instantiates), ["Foo"]);
    assert_eq!(
        edges_in(&result, "f", EdgeKind::Calls),
        ["Billing::ChargeCard.call", "foo.new"]
    );
    assert_eq!(edges_in(&result, "f", EdgeKind::References), ["Billing::ChargeCard"]);
}

// Pinned (extractCall 5631-5639 with isRubyConstantPath 332-337): a top-level constant path `::Foo` is a constant and
// is referenced as written; a path through a value, `obj::Thing`, names no constant and only calls.
#[test]
fn recovery_u3_ruby_rooted_constant_path_is_referenced_and_a_value_path_is_not() {
    let native = Native {
        functions: &["method"],
        calls: &["call"],
        ..Native::bound("ruby", Language::Ruby)
    };
    let result = extract_checked("src/test.rb", "def f\n  ::Foo.call\n  obj::Thing.go\nend\n", &native);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["::Foo.call", "obj::Thing.go"]);
    assert_eq!(edges_in(&result, "f", EdgeKind::References), ["::Foo"]);
}

// Pinned (extractCall 5594, Ruby): a call with no method name, the `obj.(1)` call form, emits nothing. Guard: the
// generic callee fields name nothing here today either.
#[test]
fn guard_recovery_u3_ruby_call_without_a_method_name_emits_nothing() {
    let native = Native {
        functions: &["method"],
        calls: &["call", "method_call"],
        ..Native::new("ruby", Language::Ruby)
    };
    let result = extract_checked("src/test.rb", "def f\n  obj.(1)\nend\n", &native);
    assert!(edges_in(&result, "f", EdgeKind::Calls).is_empty());
}

// Pinned (extractCall 6416-6430, Python remaining receiver): an attribute chain keeps its source text, and a
// subscript receiver keeps its text too.
#[test]
fn recovery_u3_python_attribute_and_subscript_receivers_keep_their_text() {
    let native = Native {
        functions: &["function_definition"],
        calls: &["call"],
        ..Native::new("python", Language::Python)
    };
    let result = extract_checked(
        "src/test.py",
        "def f():\n    self.data.append(x)\n    d[k].append(v)\n",
        &native,
    );
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["self.data.append", "d[k].append"]);
}

// Pinned (extractCall 6316-6324 and 6339-6341, Python call receiver): `rows.setdefault(k, []).append(v)` re-encodes
// the inner callee; `make().run()` likewise. Each inner call is visited on its own after its outer call.
#[test]
fn recovery_u3_python_call_result_receivers_encode_the_inner_callee() {
    let native = Native {
        functions: &["function_definition"],
        calls: &["call"],
        ..Native::new("python", Language::Python)
    };
    let result = extract_checked(
        "src/test.py",
        "def f():\n    rows.setdefault(k, []).append(v)\n    make().run()\n",
        &native,
    );
    assert_eq!(
        edges_in(&result, "f", EdgeKind::Calls),
        ["rows.setdefault().append", "rows.setdefault", "make().run", "make"]
    );
}

// Pinned (extractCall 6340-6341, Python): an inner callee that is not a plain name or member chain, `arr[0]`, makes
// the outer call emit nothing. The inner call `arr[0]()` still falls through to its own callee text.
#[test]
fn recovery_u3_python_unnameable_inner_callee_drops_the_outer_call_only() {
    let native = Native {
        functions: &["function_definition"],
        calls: &["call"],
        ..Native::new("python", Language::Python)
    };
    let result = extract_checked("src/test.py", "def f():\n    arr[0]().run()\n", &native);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["arr[0]"]);
}

// Pinned (extractCall 6439-6453, C# member_access_expression): a call on an invocation receiver encodes
// `Foo.Create().Bar`, while a non-call receiver keeps the full member text, `this.Other` included.
#[test]
fn recovery_u3_csharp_receivers_encode_the_factory_chain_and_keep_plain_members() {
    let native = Native {
        classes: &["class_declaration"],
        methods: &["method_declaration"],
        calls: &["invocation_expression"],
        ..Native::new("csharp", Language::Csharp)
    };
    let result = extract_checked(
        "src/C.cs",
        "class C { void F() { Foo.Create(args).Bar(); obj.Method(); Helper(); this.Other(); Ns.Type.Run(); } }",
        &native,
    );
    assert_eq!(
        edges_in(&result, "F", EdgeKind::Calls),
        ["Foo.Create().Bar", "Foo.Create", "obj.Method", "Helper", "this.Other", "Ns.Type.Run"]
    );
}
