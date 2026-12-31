// codechi:test zit
//! Sibling tests for `receiver_call_name` (f2b04c92 tree-sitter.ts:6131-6432, the member-call receiver ladder) on
//! each language's native parse.

use super::receiver_call_name;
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

/// The name of the call of `kind` written as `call`, whose callee's first named child is its receiver and whose
/// method is the `property` / `field` (else the second named child, a Kotlin or Swift suffix read to its name).
fn name_of(grammar: &str, language: Language, source: &str, kind: &str, call: &str) -> String {
    let mut name = None;
    with_syntax(grammar, source, |root| {
        let node = find_text(root, kind, call, source).expect("the fixture writes the call");
        let func = node
            .child_by_field_name("function")
            .or_else(|| node.named_child(0))
            .expect("the call has a callee");
        let receiver = func.named_child(0).expect("the callee has a receiver");
        let property = func
            .child_by_field_name("property")
            .or_else(|| func.child_by_field_name("field"))
            .or_else(|| func.named_child(1))
            .expect("the callee names a method");
        let method = match property.kind() {
            "navigation_suffix" => property.named_child(property.named_child_count() - 1).expect("a suffix name"),
            _ => property,
        };
        name = Some(receiver_call_name(receiver, func, &source[method.byte_range()], &WalkSource::utf8(source), language));
    });
    name.expect("the fixture parsed")
}

const RUST: &str = "fn f() { self.m(); self.services.store.put(); x.foo().bar(); Foo::new().bar(); (a).b(); }";
const GO: &str = "package x\nfunc f() { target.conn.Exec(); a.b.c.D(); New().Method() }\n";
const KOTLIN: &str = "fun f() { engine.pump.drain(); a?.b?.c(); this.engine.drain(); a.b.c.d.e.f() }\n";
const SWIFT: &str = "func f() {\n    API.Controller.query()\n    self.store.load()\n    Self.A.b()\n    \
                     let e = !Settings.Defaults.isOn()\n}\n";
const PYTHON: &str = "d.setdefault(k, []).append(v)\narr[0]().run()\nself.data.append(x)\nd[k].append(x)\n";
const CPP: &str = "void f() { obj.field.method(); mgr.view().render(); }";

fn rust(call: &str) -> String {
    name_of("rust", Language::Rust, RUST, "call_expression", call)
}

fn go(call: &str) -> String {
    name_of("go", Language::Go, GO, "call_expression", call)
}

fn kotlin(call: &str) -> String {
    name_of("kotlin", Language::Kotlin, KOTLIN, "call_expression", call)
}

fn swift(call: &str) -> String {
    name_of("swift", Language::Swift, SWIFT, "call_expression", call)
}

fn python(call: &str) -> String {
    name_of("python", Language::Python, PYTHON, "call", call)
}

fn cpp(call: &str) -> String {
    name_of("cpp", Language::Cpp, CPP, "call_expression", call)
}

// tree-sitter.ts:6131-6141 (#1585, #1861): Rust `self.m()` keeps `self.` so the resolver reads the owner.
#[test]
fn a_rust_self_receiver_keeps_self() {
    assert_eq!(rust("self.m()"), "self.m");
}

// tree-sitter.ts:6160-6170 (#2836): a Rust field and call chain on a name keeps the chain, calls as `name()`.
#[test]
fn a_rust_field_or_call_chain_keeps_the_chain() {
    assert_eq!(rust("self.services.store.put()"), "self.services.store.put");
    assert_eq!(rust("x.foo().bar()"), "x.foo().bar");
}

// tree-sitter.ts:6171-6238 (#645): a Rust associated-function result re-encodes as `<path>().<method>`.
#[test]
fn a_rust_associated_function_result_reencodes() {
    assert_eq!(rust("Foo::new().bar()"), "Foo::new().bar");
}

// tree-sitter.ts:6160-6170, 6431-6432: a parenthesized Rust receiver is no chain and keeps the bare method.
#[test]
fn a_rust_parenthesized_receiver_keeps_the_bare_method() {
    assert_eq!(rust("(a).b()"), "b");
}

// tree-sitter.ts:6343-6357 (#1276): a Go two-hop field chain keeps the chain; a longer one keeps the bare method.
#[test]
fn a_go_two_hop_field_chain_keeps_the_chain() {
    assert_eq!(go("target.conn.Exec()"), "target.conn.Exec");
    assert_eq!(go("a.b.c.D()"), "D");
}

// tree-sitter.ts:6171-6238 (#645): a Go package-level factory result re-encodes.
#[test]
fn a_go_factory_result_reencodes() {
    assert_eq!(go("New().Method()"), "New().Method");
}

// tree-sitter.ts:460, 6358-6372: a Kotlin chain of up to four segments keeps the chain, `?.` read as `.`.
#[test]
fn a_kotlin_receiver_chain_keeps_the_chain() {
    assert_eq!(kotlin("engine.pump.drain()"), "engine.pump.drain");
    assert_eq!(kotlin("a?.b?.c()"), "a.b.c");
    assert_eq!(kotlin("this.engine.drain()"), "this.engine.drain");
}

// tree-sitter.ts:460 (`{1,3}`): a receiver of five segments is past the chain and keeps the bare method.
#[test]
fn a_kotlin_receiver_past_four_segments_keeps_the_bare_method() {
    assert_eq!(kotlin("a.b.c.d.e.f()"), "f");
}

// tree-sitter.ts:498, 6240-6255: a Swift path of capitalized types keeps the path.
#[test]
fn a_swift_type_path_keeps_the_path() {
    assert_eq!(swift("API.Controller.query()"), "API.Controller.query");
}

// tree-sitter.ts:498 (`(?!Self\.)`, `[A-Z]`): an instance chain or a `Self` path keeps the bare method.
#[test]
fn a_swift_instance_chain_or_self_path_keeps_the_bare_method() {
    assert_eq!(swift("self.store.load()"), "load");
    assert_eq!(swift("Self.A.b()"), "b");
}

// tree-sitter.ts:6240-6255: a prefix operator on the path's head is no part of the path.
#[test]
fn a_swift_prefix_operator_on_the_path_head_is_dropped() {
    assert_eq!(swift("!Settings.Defaults.isOn()"), "Settings.Defaults.isOn");
}

// tree-sitter.ts:6316-6342 (#1683, #1748): a Python call-result receiver keeps its inner callee; an unnameable inner
// callee emits nothing.
#[test]
fn a_python_call_result_keeps_its_inner_callee() {
    assert_eq!(python("d.setdefault(k, []).append(v)"), "d.setdefault().append");
    assert_eq!(python("arr[0]().run()"), "");
}

// tree-sitter.ts:6416-6430 (#66): any other Python receiver keeps its text as the qualifier.
#[test]
fn a_python_attribute_or_subscript_receiver_keeps_its_text() {
    assert_eq!(python("self.data.append(x)"), "self.data.append");
    assert_eq!(python("d[k].append(x)"), "d[k].append");
}

// tree-sitter.ts:6171-6238 (#645): a C++ call-result receiver re-encodes any inner callee.
#[test]
fn a_cpp_call_result_reencodes() {
    assert_eq!(cpp("mgr.view().render()"), "mgr.view().render");
}

// tree-sitter.ts:6431-6432: a C++ field chain is none of the kept shapes and keeps the bare method.
#[test]
fn a_cpp_field_chain_keeps_the_bare_method() {
    assert_eq!(cpp("obj.field.method()"), "method");
}

// tree-sitter.ts:6279-6303 (#1496): the TS/JS rules take a TS receiver; `this.<field>` keeps the field.
#[test]
fn a_ts_receiver_takes_the_ts_rules() {
    let source = "class A { m() { this.mailer.send(); } }";
    let name = name_of("typescript", Language::Typescript, source, "call_expression", "this.mailer.send()");
    assert_eq!(name, "this.mailer.send");
}
