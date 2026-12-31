// codechi:test rit
use super::is_dart_static_member;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_static_constant_enum_and_named_constructor_are_static() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("a.dart", "class Box {\n  factory Box.named() => Box();\n}\n");
        let mut method = node("s", NodeKind::Method, "run", "Box::run", "a.dart", Language::Dart, 2);
        method.is_static = Some(true);
        let constant = node("c", NodeKind::Constant, "key", "Box::key", "a.dart", Language::Dart, 2);
        let value = node("v", NodeKind::EnumMember, "red", "Color::red", "a.dart", Language::Dart, 2);
        let mut ctor = node("n", NodeKind::Method, "named", "Box::named", "a.dart", Language::Dart, 2);
        ctor.start_column = 2;
        let memo = ExactNameMemo::default();
        for n in [&method, &constant, &value, &ctor] {
            assert!(super::is_dart_static_member(n, &ctx, &memo), "{}", n.id);
        }
    }

    #[test]
    fn zit_instance_getter_sharing_constructor_name_is_not_static() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("a.dart", "class Box {\n  Object get error => 0;\n  factory Box.error() => Box();\n}\n");
        let getter = node("g", NodeKind::Method, "error", "Box::error", "a.dart", Language::Dart, 2);
        assert!(!super::is_dart_static_member(&getter, &ctx, &ExactNameMemo::default()));
    }
}
