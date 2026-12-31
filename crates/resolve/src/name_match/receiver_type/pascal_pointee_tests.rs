// codechi:test rit
//! What a Pascal pointer or class-reference type stands for. Expected values from fork name-matcher.ts:23407-23425.

use super::pascal_pointee::pascal_pointee;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

const TYPES: &str = "type\n  PFoo = ^TFoo;\n  TFooClass = class of TFoo;\n  TBar = TFoo;\n  PBaz = { ^TQux } ^TBaz; // = ^TNot\n  PCase = Class Of TFoo;\n";

#[test]
fn zut_pascal_pointee() {
    let alias = |name: &str, language, line| node(name, NodeKind::TypeAlias, name, name, "u.pas", language, line);
    let mut ctx = context_of(vec![
        alias("PFoo", Language::Pascal, 2),
        alias("TFooClass", Language::Pascal, 3),
        alias("TBar", Language::Pascal, 4),
        alias("PBaz", Language::Pascal, 5),
        alias("PCase", Language::Pascal, 6),
        alias("PTs", Language::Typescript, 2),
        node("PClass", NodeKind::Class, "PClass", "PClass", "u.pas", Language::Pascal, 2),
    ]);
    ctx.add_file("u.pas", TYPES);
    for (type_name, expected) in [
        ("PFoo", Some("TFoo")),
        ("pfoo", Some("TFoo")),
        ("TFooClass", Some("TFoo")),
        ("PCase", Some("TFoo")),
        ("PBaz", Some("TBaz")),
        ("TBar", None),
        ("PTs", None),
        ("PClass", None),
        ("Missing", None),
    ] {
        assert_eq!(pascal_pointee(type_name, &ctx).as_deref(), expected, "{type_name}");
    }
}
