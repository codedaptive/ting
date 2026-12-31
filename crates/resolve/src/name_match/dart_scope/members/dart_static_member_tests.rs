// codechi:test rit
use super::dart_static_member;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_static_lookup_finds_static_method_constant_enum_and_constructor() {
        let owner = node("a", NodeKind::Class, "A", "A", "a.dart", Language::Dart, 1);
        let mut method = node("m", NodeKind::Method, "go", "A::go", "a.dart", Language::Dart, 2);
        method.is_static = Some(true);
        let constant = node("c", NodeKind::Constant, "key", "A::key", "a.dart", Language::Dart, 3);
        let color = node("color", NodeKind::Enum, "Color", "Color", "color.dart", Language::Dart, 1);
        let value = node("v", NodeKind::EnumMember, "red", "Color::red", "color.dart", Language::Dart, 2);
        let mut constructor = node("n", NodeKind::Method, "named", "A::named", "a.dart", Language::Dart, 4);
        constructor.start_column = 1;
        let mut ctx = context_of(vec![owner, color, method, constant, value, constructor]);
        ctx.add_file("a.dart", "class A {\n static void go() {}\n static const key = 1;\n factory A.named() => A();\n}\n");
        ctx.add_file("color.dart", "enum Color {\n red\n}\n");
        let r = uref("f", "go", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        let memo = ExactNameMemo::default();
        for (owner, name, id) in [("A", "go", "m"), ("A", "key", "c"), ("Color", "red", "v"), ("A", "named", "n")] {
            assert_eq!(super::dart_static_member(owner, name, &r, &ctx, &memo, None).map(|n| n.id), Some(id.into()));
        }
    }

    #[test]
    fn zit_static_lookup_excludes_setter_even_when_static_flag_is_set() {
        let owner = node("a", NodeKind::Class, "A", "A", "a.dart", Language::Dart, 1);
        let mut setter = node("s", NodeKind::Method, "value", "A::value", "a.dart", Language::Dart, 2);
        setter.is_static = Some(true);
        let mut ctx = context_of(vec![owner, setter]);
        ctx.add_file("a.dart", "class A {\n  static set value(int n) {}\n}\n");
        let r = uref("f", "value", EdgeKind::Calls.into(), "a.dart", Language::Dart, 3);
        assert!(super::dart_static_member("A", "value", &r, &ctx, &ExactNameMemo::default(), None).is_none());
    }

    #[test]
    fn zit_static_lookup_respects_owner_filter() {
        let a = node("a", NodeKind::Class, "A", "A", "a.dart", Language::Dart, 1);
        let b = node("b", NodeKind::Class, "A", "A", "b.dart", Language::Dart, 1);
        let mut method = node("m", NodeKind::Method, "go", "A::go", "a.dart", Language::Dart, 2);
        method.is_static = Some(true);
        let ctx = context_of(vec![a, b, method]);
        let r = uref("f", "go", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        assert!(super::dart_static_member("A", "go", &r, &ctx, &ExactNameMemo::default(), Some(&|n| n.id == "b")).is_none());
    }
}
