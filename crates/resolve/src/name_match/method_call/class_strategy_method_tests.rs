// codechi:test rit
//! The method a call through a class reaches on it.

use crate::name_match::ruby_scope::RubyMemo;
use super::class_strategy_method::class_strategy_method;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const FILE: &str = "class Base {
    func check() {}
}
class Store: Base {
    func save() {}
    class Inner {
        func save() {}
    }
}
";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn its_own_method_then_an_inherited_one() {
    let ctx = swift_project(&[("Sources/A/S.swift", FILE)]);
    let store = node_at(&ctx, "Sources/A/S.swift", 4);
    let save = class_strategy_method(&store, "save", &ctx, &RubyMemo::default(), None).expect("save");
    assert_eq!(save.qualified_name, "Store::save");
    let check = class_strategy_method(&store, "check", &ctx, &RubyMemo::default(), None).expect("check");
    assert_eq!(check.qualified_name, "Base::check");
    assert!(class_strategy_method(&store, "gone", &ctx, &RubyMemo::default(), None).is_none());
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_nested_class_reaches_its_own_method() {
    let ctx = swift_project(&[("Sources/A/S.swift", FILE)]);
    let inner = node_at(&ctx, "Sources/A/S.swift", 6);
    let save = class_strategy_method(&inner, "save", &ctx, &RubyMemo::default(), None).expect("save");
    assert_eq!(save.qualified_name, "Store::Inner::save");
}

fn php(kind: ::shared::NodeKind, qn: &str, file: &str, start: u32, end: u32) -> ::shared::Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = ::resolve_base::test_support::node(qn, kind, name, qn, file, ::shared::Language::Php, start);
    n.end_line = end;
    n
}

/// Fork name-matcher.ts:31104-31110: a PHP class's own method, else what its traits and ancestors reach
/// (`phpAncestorMethod`, :9349-9368). The route under test is `class_strategy_method`'s own: `find_own_method` answers
/// `own` (which `php_ancestor_method` alone leaves unanswered), and the PHP branch then hands the rest to
/// `php_ancestor_method`, so Laravel's `Pivot` takes `getForeignKey` from its trait `AsPivot`, not `Model`.
#[test]
fn a_php_class_reaches_its_traits_before_its_parent() {
    use ::shared::NodeKind::{Class, Method, Trait};
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    let ns = "<?php\nnamespace Eloquent;\n";
    ctx.add_file("pivot.php", &format!("{ns}class Pivot extends Model {{\n    use AsPivot;\n    function own() {{}}\n}}\n"));
    ctx.add_file("as_pivot.php", &format!("{ns}trait AsPivot {{\n    function getForeignKey() {{}}\n}}\n"));
    ctx.add_file("model.php", &format!("{ns}class Model {{\n    function getForeignKey() {{}}\n    function save() {{}}\n}}\n"));
    for n in [
        php(Class, "Eloquent::Pivot", "pivot.php", 3, 6),
        php(Method, "Eloquent::Pivot::own", "pivot.php", 5, 5),
        php(Trait, "Eloquent::AsPivot", "as_pivot.php", 3, 5),
        php(Method, "Eloquent::AsPivot::getForeignKey", "as_pivot.php", 4, 4),
        php(Class, "Eloquent::Model", "model.php", 3, 6),
        php(Method, "Eloquent::Model::getForeignKey", "model.php", 4, 4),
        php(Method, "Eloquent::Model::save", "model.php", 5, 5),
    ] {
        ctx.add_node(n);
    }
    let pivot = php(Class, "Eloquent::Pivot", "pivot.php", 3, 6);
    let rows = [
        ("own", Some("Eloquent::Pivot::own")),
        ("getForeignKey", Some("Eloquent::AsPivot::getForeignKey")),
        ("save", Some("Eloquent::Model::save")),
        ("gone", None),
    ];
    for (name, expected) in rows {
        let found = class_strategy_method(&pivot, name, &ctx, &RubyMemo::default(), None);
        assert_eq!(found.map(|m| m.qualified_name), expected.map(String::from), "{name}");
    }
}

/// Fork name-matcher.ts:31086-31110: `kind` puts a Ruby class's `def self.build` or `def build` (one qualified name)
/// first; a Ruby class's inherited method is what its ancestry reaches (`rubyAncestorMethod`, :9086-9098), a `Class`
/// kind's through what the class extends.
#[test]
fn zut_a_ruby_class_takes_the_kind_asked_for_then_its_ancestors() {
    use crate::name_match::ruby_scope::ruby_fixture::{ruby_node, ruby_project};
    use crate::name_match::ruby_scope::RubyMethodKind::{Class, Instance};
    use ::shared::NodeKind;
    let mut ctx = ruby_project();
    let w = "lib/widget.rb";
    ctx.add_file(w, "class Gadget\n  def make; end\n  def self.make; end\nend\n");
    let gadget = ruby_node("gadget", NodeKind::Class, "Gadget", w, (1, 4), false);
    ctx.add_node(gadget.clone());
    ctx.add_node(ruby_node("gadget-make", NodeKind::Method, "Gadget::make", w, (2, 2), false));
    ctx.add_node(ruby_node("gadget-self-make", NodeKind::Method, "Gadget::make", w, (3, 3), true));
    let widget = ruby_node("widget", NodeKind::Class, "Shop::Widget", "lib/base.rb", (16, 25), false);
    for (class, name, kind, expected) in [
        (&gadget, "make", Some(Class), Some("gadget-self-make")),
        (&gadget, "make", Some(Instance), Some("gadget-make")),
        (&gadget, "make", None, Some("gadget-make")),
        (&widget, "go", Some(Class), Some("widget-go")),
        (&widget, "helper", None, Some("helpers-helper")),
        (&widget, "find", Some(Class), Some("finder-find")),
        (&widget, "gone", None, None),
    ] {
        let found = class_strategy_method(class, name, &ctx, &RubyMemo::default(), kind);
        assert_eq!(found.map(|m| m.id), expected.map(String::from), "{} {name} {kind:?}", class.qualified_name);
    }
}
