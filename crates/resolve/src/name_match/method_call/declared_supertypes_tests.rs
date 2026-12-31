// codechi:test rit
//! The supertypes a class declaration names.

use super::declared_supertypes::declared_supertypes;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use crate::test_support::node_at;
use crate::test_support::swift_project;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn zut_a_swift_type_through_all_its_declarations() {
    let ctx = swift_project(&[(
        "Sources/A/T.swift",
        "class Base {}\nprotocol Marker {}\nclass Leaf: Base {}\nextension Leaf: Marker {}\n",
    )]);
    let leaf = node_at(&ctx, "Sources/A/T.swift", 3);
    assert_eq!(declared_supertypes(&leaf, &ctx), ["Base", "Marker"]);
}

#[test]
fn zut_a_kotlin_head_and_python_not_read_yet() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a/A.kt", "class A : Base(), Marker {\n}\n");
    ctx.add_file("a/a.py", "class A(Base):\n    pass\n");
    let kt = node(
        "k",
        NodeKind::Class,
        "A",
        "A",
        "a/A.kt",
        Language::Kotlin,
        1,
    );
    let py = node(
        "p",
        NodeKind::Class,
        "A",
        "A",
        "a/a.py",
        Language::Python,
        1,
    );
    assert_eq!(declared_supertypes(&kt, &ctx), ["Base", "Marker"]);
    assert!(declared_supertypes(&py, &ctx).is_empty());
}

// Fork 4fdda779 name-matcher.ts:23142-23145, 23160-23162, 23174-23188.
fn js_supers(source: &str, name: &str, language: Language, line: u32) -> Vec<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.js", source);
    let cls = node("cls", NodeKind::Class, name, name, "src/a.js", language, line);
    declared_supertypes(&cls, &ctx)
}

macro_rules! js_super_test {
    ($test:ident, $source:expr, $name:expr, $lang:expr, $line:expr, $expected:expr) => {
        #[test]
        fn $test() {
            assert_eq!(js_supers($source, $name, $lang, $line), $expected);
        }
    };
}

js_super_test!(zut_js_supertypes_extends, "class A extends X {}", "A", Language::Javascript, 1, ["X"]);
js_super_test!(zut_js_supertypes_qualified, "class A extends ns.X {}", "A", Language::Javascript, 1, ["X"]);
js_super_test!(zut_js_supertypes_generics, "class EditorPane<M extends object = object> extends Composite<M> {}", "EditorPane", Language::Typescript, 1, ["Composite"]);
js_super_test!(zut_js_supertypes_extends_and_implements, "class A extends B implements C {}", "A", Language::Typescript, 1, ["B"]);
js_super_test!(zut_js_supertypes_multiline, "class A\r\n  extends B\r\n{", "A", Language::Javascript, 1, ["B"]);
js_super_test!(zut_js_supertypes_decorator, "@decorate({x: 1})\nclass A extends B {}", "A", Language::Typescript, 1, ["B"]);
js_super_test!(zut_js_supertypes_second_minified_class, "class Fc extends Lr{} class Hp extends Zz{}", "Hp", Language::Javascript, 1, ["Zz"]);
js_super_test!(zut_js_supertypes_tsx, "class A extends B {}", "A", Language::Tsx, 1, ["B"]);
js_super_test!(zut_js_supertypes_jsx, "class A extends B {}", "A", Language::Jsx, 1, ["B"]);
js_super_test!(zut_js_supertypes_interface, "interface A extends ns.B {}", "A", Language::Typescript, 1, ["B"]);
js_super_test!(zut_js_supertypes_arrow_in_generic, "class A<T extends (x: X) => Y> extends B<T> {}", "A", Language::Typescript, 1, ["B"]);
js_super_test!(zut_js_supertypes_arrow_then_second_constraint, "class A<T extends (x: X) => U, V extends W> extends B {}", "A", Language::Typescript, 1, ["B"]);
js_super_test!(zut_js_supertypes_eighth_line, "class A\n\n\n\n\n\n\n extends B\n{}", "A", Language::Javascript, 1, ["B"]);

#[test]
fn zut_js_supertypes_implements_only() {
    assert!(js_supers("class A implements B {}", "A", Language::Typescript, 1).is_empty());
    assert_eq!(js_supers("class A extends B {}", "A", Language::Typescript, 1), ["B"]);
}

#[test]
fn zut_js_supertypes_no_heritage() {
    assert!(js_supers("class A {}", "A", Language::Javascript, 1).is_empty());
    assert_eq!(js_supers("class A extends B {}", "A", Language::Javascript, 1), ["B"]);
}

// Fork 4fdda779 name-matcher.ts:23142-23147: the class's line and the two after it, `= class(...)`'s list.
const PASCAL_TYPES: &str = "  TECDSA = class(TSigningBase)
  TChild = class sealed (Unit.TBase, IFoo,
    Ns::IBar)
  end;
  TMeta = CLASS abstract(TFoo, object, metaclass)
  end;
  TPlain = class
  end;
  TEnd = record
  end;

  TSealed = class sealed(TBase, IFoo)
";

#[test]
fn zut_pascal_supertypes() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("u.pas", PASCAL_TYPES);
    let rows: [(&str, u32, Vec<&str>); 6] = [
        ("TECDSA", 1, vec!["TSigningBase"]),
        ("TChild", 2, vec!["TBase", "IFoo", "IBar"]),
        ("TMeta", 5, vec!["TFoo"]),
        ("TPlain", 7, vec![]),
        ("TEnd", 9, vec![]),
        ("TSealed", 12, vec!["TBase", "IFoo"]),
    ];
    for (name, line, expected) in rows {
        let cls = node(name, NodeKind::Class, name, name, "u.pas", Language::Pascal, line);
        assert_eq!(declared_supertypes(&cls, &ctx), expected, "{name}");
    }
}

/// Fork name-matcher.ts:23142-23145, 23160: the name `extends` gives in the class's first three lines, by its last
/// `\` segment.
#[test]
fn zut_a_php_class_extends_in_its_first_three_lines() {
    let rows: [(&str, &[&str]); 5] = [
        ("<?php\nnamespace App;\nclass Page extends \\App\\Models\\Entity {\n}\n", &["Entity"]),
        ("<?php\nnamespace App;\nclass Page\n    extends Base\n{\n}\n", &["Base"]),
        ("<?php\nnamespace App;\nclass Page\n\n\n    extends Base\n{\n}\n", &[]),
        ("<?php\nnamespace App;\nclass Page implements Countable {\n}\n", &[]),
        ("<?php\nnamespace App;\nclass Page extends Base implements Countable {\n}\n", &["Base"]),
    ];
    for (source, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file("app/Page.php", source);
        let cls = node("cls", NodeKind::Class, "Page", "App::Page", "app/Page.php", Language::Php, 3);
        assert_eq!(declared_supertypes(&cls, &ctx), expected, "{source}");
    }
}
