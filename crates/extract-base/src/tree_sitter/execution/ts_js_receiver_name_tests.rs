// codechi:test zit
//! Sibling tests for `ts_js_receiver_name` (f2b04c92 tree-sitter.ts:6279-6415, the TS/JS rungs of the member-call
//! receiver ladder) on native TypeScript calls.

use super::{peel_ts_js_receiver, ts_js_receiver_name};
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::shared::Language;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "class A extends B { m() { this.mailer.send(); this.#items.add(); this.items[0].save(); \
                      this['svc'].start(); this.a.b.run(); super.x.run(); } } \
                      make().run(); a.b().run(); arr[0]().run(); (await load<T>()).run(); a.b.c.run(); a?.b.run(); \
                      a[0].run(); new Runner().run(); new this.constructor().copy(); new (f())().m(); \
                      window.App.init(); (a ?? b).map();";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

/// The name of the TypeScript member call written as `call`, its receiver peeled as the member-call path peels it.
fn name_of(call: &str) -> String {
    let mut name = None;
    with_syntax("typescript", SOURCE, |root| {
        let node = find_text(root, "call_expression", call).expect("the fixture writes the call");
        let func = node.child_by_field_name("function").expect("the call has a callee");
        let object = func.child_by_field_name("object").expect("the callee has a receiver");
        let method = func.child_by_field_name("property").expect("the callee names a method");
        let receiver = peel_ts_js_receiver(object);
        name = Some(ts_js_receiver_name(
            receiver,
            func,
            &SOURCE[method.byte_range()],
            &WalkSource::utf8(SOURCE),
            Language::Typescript,
        ));
    });
    name.expect("the fixture parsed")
}

// tree-sitter.ts:6279-6303 (#1496, #1987): a field of the enclosing class keeps `this.<field>`, a private one its `#`.
#[test]
fn a_this_field_receiver_keeps_the_field() {
    assert_eq!(name_of("this.mailer.send()"), "this.mailer.send");
    assert_eq!(name_of("this.#items.add()"), "this.#items.add");
}

// tree-sitter.ts:6304-6315: an element of a field is `this.<field>[]`; a string key names the field itself.
#[test]
fn a_this_subscript_receiver_keeps_the_field_element() {
    assert_eq!(name_of("this.items[0].save()"), "this.items[].save");
    assert_eq!(name_of("this['svc'].start()"), "this.svc.start");
}

// tree-sitter.ts:6316-6342 (#1683): a call-result receiver keeps its inner callee as `<inner>().<method>`.
#[test]
fn a_call_result_receiver_keeps_its_inner_callee() {
    assert_eq!(name_of("make().run()"), "make().run");
    assert_eq!(name_of("a.b().run()"), "a.b().run");
}

// tree-sitter.ts:6338-6341 (#2586): TypeScript's `await load<T>()` peels the `await` off the inner callee.
#[test]
fn an_awaited_generic_inner_callee_is_peeled() {
    assert_eq!(name_of("(await load<T>()).run()"), "load().run");
}

// tree-sitter.ts:6341: an inner callee that is no name or member chain emits nothing.
#[test]
fn an_unnameable_inner_callee_emits_nothing() {
    assert_eq!(name_of("arr[0]().run()"), "");
}

// tree-sitter.ts:6373-6384 (#1566): an identifier-rooted chain keeps the whole call path, `?.` read as `.`.
#[test]
fn an_identifier_rooted_chain_keeps_its_path() {
    assert_eq!(name_of("a.b.c.run()"), "a.b.c.run");
    assert_eq!(name_of("a?.b.run()"), "a.b.run");
}

// tree-sitter.ts:6383: an identifier-rooted chain with a subscript is no plain path and emits nothing.
#[test]
fn an_identifier_rooted_chain_with_a_subscript_emits_nothing() {
    assert_eq!(name_of("a[0].run()"), "");
}

// tree-sitter.ts:6385-6402: a constructed receiver keeps its class, `new C().<method>`.
#[test]
fn a_constructed_receiver_keeps_its_class() {
    assert_eq!(name_of("new Runner().run()"), "new Runner().run");
}

// tree-sitter.ts:6399-6402: `new this.constructor()` is the enclosing class and keeps the bare method.
#[test]
fn a_constructed_this_class_keeps_the_bare_method() {
    assert_eq!(name_of("new this.constructor().copy()"), "copy");
}

// tree-sitter.ts:6398: a constructor that is no name or member chain emits nothing.
#[test]
fn an_unnameable_constructor_emits_nothing() {
    assert_eq!(name_of("new (f())().m()"), "");
}

// tree-sitter.ts:6403-6415, 749-759: `this`, `super` and `window` chains keep the bare method.
#[test]
fn a_this_super_or_window_chain_keeps_the_bare_method() {
    assert_eq!(name_of("this.a.b.run()"), "run");
    assert_eq!(name_of("super.x.run()"), "run");
    assert_eq!(name_of("window.App.init()"), "init");
}

// tree-sitter.ts:6403-6415: any other receiver has no static type and emits nothing.
#[test]
fn an_untyped_receiver_emits_nothing() {
    assert_eq!(name_of("(a ?? b).map()"), "");
}
