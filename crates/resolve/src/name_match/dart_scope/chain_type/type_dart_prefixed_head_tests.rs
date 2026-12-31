// codechi:test rit
use super::type_dart_prefixed_head;
use super::super::chain_text::DartChainLink;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn link(name: &str, call: bool) -> DartChainLink {
    DartChainLink { name: name.into(), type_args: vec![], call, index: false }
}

mod integration {
    use super::*;

    // Fork name-matcher.ts:5782-5784: a prefixed type preserves its declaring file as owner.
    #[test]
    fn zit_prefixed_type_keeps_imported_owner() {
        let mut ctx = context_of(vec![node("foo", NodeKind::Class, "Foo", "Foo", "lib/a.dart", Language::Dart, 1)]);
        ctx.add_file("pubspec.yaml", "name: app\n");
        ctx.add_file("lib/main.dart", "import 'a.dart' as p;\n");
        ctx.add_file("lib/a.dart", "class Foo {}\n");
        let r = uref("caller", "run", EdgeKind::Calls.into(), "lib/main.dart", Language::Dart, 1);
        let value = super::type_dart_prefixed_head("p", &link("Foo", false), &r, &ctx, &ExactNameMemo::default(), 0).unwrap();
        assert_eq!(value.type_name, "Foo");
        assert!(value.is_static);
        assert_eq!(value.owner.as_deref(), Some("lib/a.dart"));
    }

    // Fork name-matcher.ts:5787-5790: a prefixed function call takes its declared return type.
    #[test]
    fn zit_prefixed_function_call_returns_declared_type() {
        let mut function = node("make", NodeKind::Function, "make", "make", "lib/a.dart", Language::Dart, 1);
        function.return_type = Some("Foo".into());
        let mut ctx = context_of(vec![function]);
        ctx.add_file("pubspec.yaml", "name: app\n");
        ctx.add_file("lib/main.dart", "import 'a.dart' as p;\n");
        ctx.add_file("lib/a.dart", "Foo make() => Foo();\n");
        let r = uref("caller", "run", EdgeKind::Calls.into(), "lib/main.dart", Language::Dart, 1);
        let value = super::type_dart_prefixed_head("p", &link("make", true), &r, &ctx, &ExactNameMemo::default(), 0).unwrap();
        assert_eq!(value.type_name, "Foo");
        assert!(!value.is_static);
    }

    // Fork name-matcher.ts:5791-5794: a prefixed top-level constant uses the value it holds.
    #[test]
    fn zit_prefixed_constant_uses_held_type() {
        let constant = node("config", NodeKind::Constant, "config", "config", "lib/a.dart", Language::Dart, 1);
        let mut ctx = context_of(vec![constant]);
        ctx.add_file("pubspec.yaml", "name: app\n");
        ctx.add_file("lib/main.dart", "import 'a.dart' as p;\n");
        ctx.add_file("lib/a.dart", "final Foo config = Foo();\n");
        let r = uref("caller", "run", EdgeKind::Calls.into(), "lib/main.dart", Language::Dart, 1);
        let value = super::type_dart_prefixed_head("p", &link("config", false), &r, &ctx, &ExactNameMemo::default(), 0).unwrap();
        assert_eq!(value.type_name, "Foo");
        assert!(!value.is_static);
    }
}
