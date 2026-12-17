// codechi:test zit
//! Sibling tests for `method_invocation_name` (f2b04c92 tree-sitter.ts:5836-5910) on native Java and PHP parses.

use super::method_invocation_name;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::shared::Language;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const JAVA: &str = "class A { void m() { foo.bar(); this.bar(); super.bar(); Foo.getInstance().bar(); \
                    Foo.create(cfg).bar(); this.userbo.toLogin2(); a.b.c(); } }";
const PHP: &str = "<?php\n$repo->save(); $this->save(); Cls::for($x)->m(); parent::boot(); static::create(); \
                   Repo::find();\n";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str, source: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &source[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text, source))
}

/// The name of the call of `kind` written as `call`, read through its `name` and its `object` (or PHP `scope`).
fn name_of(grammar: &str, language: Language, source: &str, kind: &str, call: &str) -> String {
    let mut name = None;
    with_syntax(grammar, source, |root| {
        let node = find_text(root, kind, call, source).expect("the fixture writes the call");
        let method = node.child_by_field_name("name").expect("the call names its method");
        let object = node
            .child_by_field_name("object")
            .or_else(|| node.child_by_field_name("scope"))
            .expect("the call has a receiver");
        name = Some(method_invocation_name(method, object, &WalkSource::utf8(source), language));
    });
    name.expect("the fixture parsed")
}

fn java(call: &str) -> String {
    name_of("java", Language::Java, JAVA, "method_invocation", call)
}

fn php(kind: &str, call: &str) -> String {
    name_of("php", Language::Php, PHP, kind, call)
}

// tree-sitter.ts:5904-5908: a named receiver qualifies the method.
#[test]
fn a_java_named_receiver_qualifies_the_method() {
    assert_eq!(java("foo.bar()"), "foo.bar");
}

// tree-sitter.ts:5904-5906: `this` and `super` receivers collapse to the bare method.
#[test]
fn a_java_this_or_super_receiver_collapses() {
    assert_eq!(java("this.bar()"), "bar");
    assert_eq!(java("super.bar()"), "bar");
}

// tree-sitter.ts:5867-5884 (#645): a static-factory chain keeps the factory with its arguments dropped.
#[test]
fn a_java_factory_chain_keeps_its_factory_without_arguments() {
    assert_eq!(java("Foo.getInstance().bar()"), "Foo.getInstance().bar");
    assert_eq!(java("Foo.create(cfg).bar()"), "Foo.create().bar");
}

// tree-sitter.ts:5888-5893: the field after `this.` is the receiver the resolver looks up in the class.
#[test]
fn a_java_this_field_receiver_is_the_field() {
    assert_eq!(java("this.userbo.toLogin2()"), "userbo.toLogin2");
}

// tree-sitter.ts:5888-5896: a field access on anything but `this` keeps its whole text.
#[test]
fn a_java_field_access_on_a_name_keeps_its_text() {
    assert_eq!(java("a.b.c()"), "a.b.c");
}

// tree-sitter.ts:5900, 5904-5908: a PHP variable receiver loses its `$`; `$this` then collapses.
#[test]
fn a_php_variable_receiver_drops_its_dollar() {
    assert_eq!(php("member_call_expression", "$repo->save()"), "repo.save");
    assert_eq!(php("member_call_expression", "$this->save()"), "save");
}

// tree-sitter.ts:5840-5859 (#608): a PHP static-factory receiver is `Cls::factory().method`.
#[test]
fn a_php_static_factory_chain_keeps_its_factory() {
    assert_eq!(php("member_call_expression", "Cls::for($x)->m()"), "Cls::for().m");
}

// tree-sitter.ts:5904-5908: a scoped call on `parent` or `static` collapses; a class scope qualifies the method.
#[test]
fn a_php_scoped_call_collapses_relative_scopes_only() {
    assert_eq!(php("scoped_call_expression", "parent::boot()"), "boot");
    assert_eq!(php("scoped_call_expression", "static::create()"), "create");
    assert_eq!(php("scoped_call_expression", "Repo::find()"), "Repo.find");
}
