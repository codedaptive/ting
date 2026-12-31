// codechi:test rit
use super::type_dart_chain;
use super::super::chain_text::read_dart_chain;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    // Fork name-matcher.ts:5664: recursion stops beyond depth three.
    #[test]
    fn zit_chain_depth_over_three_returns_none() {
        let ctx = context_of(vec![]);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        let chain = read_dart_chain("'x'", 2).unwrap();
        assert!(super::type_dart_chain(&chain, &r, &ctx, &ExactNameMemo::default(), 4).is_none());
    }

    // Fork name-matcher.ts:5685-5689: every Dart object's `toString()` returns a String, so it types even an unknown receiver.
    #[test]
    fn zit_to_string_gives_string_even_when_receiver_is_unknown() {
        let ctx = context_of(vec![]);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        let text = "missing.toString()";
        let chain = read_dart_chain(text, text.len() - 1).unwrap();
        let value = super::type_dart_chain(&chain, &r, &ctx, &ExactNameMemo::default(), 0).unwrap();
        assert_eq!(value.type_name, "String");
        assert!(!value.is_static);
    }

    // Fork name-matcher.ts:5691-5697: an undeclared generic lookup types even an untyped receiver.
    #[test]
    fn zit_chain_type_argument_lookup_types_unknown_receiver() {
        let ctx = context_of(vec![]);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        let text = "context.read<LoginCubit>()";
        let chain = read_dart_chain(text, text.len() - 1).unwrap();
        let value = super::type_dart_chain(&chain, &r, &ctx, &ExactNameMemo::default(), 0).unwrap();
        assert_eq!(value.type_name, "LoginCubit");
        assert!(!value.is_static);
    }

    // Fork name-matcher.ts:5674-5677: a local binding hides the import prefix.
    #[test]
    fn zit_chain_local_binding_hides_import_prefix() {
        let source = "import 'a.dart' as p;\nvoid f(Local p) {\n  p.Foo().run();\n}\n";
        let mut method = node("method", NodeKind::Method, "Foo", "Local::Foo", "lib/local.dart", Language::Dart, 2);
        method.return_type = Some("Bar".into());
        let mut ctx = context_of(vec![
            node("imported", NodeKind::Class, "Foo", "Foo", "lib/a.dart", Language::Dart, 1),
            node("local", NodeKind::Class, "Local", "Local", "lib/local.dart", Language::Dart, 1), method,
        ]);
        ctx.add_file("pubspec.yaml", "name: app\n");
        ctx.add_file("lib/main.dart", source);
        ctx.add_file("lib/a.dart", "class Foo {}\n");
        ctx.add_file("lib/local.dart", "class Local {\n Bar Foo() => Bar();\n}\n");
        let mut r = uref("caller", "run", EdgeKind::Calls.into(), "lib/main.dart", Language::Dart, 3);
        r.column = 13;
        let end = source.find(".run()").unwrap() - 1;
        let chain = read_dart_chain(source, end).unwrap();
        let value = super::type_dart_chain(&chain, &r, &ctx, &ExactNameMemo::default(), 0).unwrap();
        assert_eq!(value.type_name, "Bar");
    }

    // Fork name-matcher.ts:5679-5681: const and new named constructors produce the constructed instance.
    #[test]
    fn zit_chain_named_constructor_produces_instance() {
        let ctx = context_of(vec![]);
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        for text in ["const Foo.named()", "new Foo.named()"] {
            let chain = read_dart_chain(text, text.len() - 1).unwrap();
            let value = super::type_dart_chain(&chain, &r, &ctx, &ExactNameMemo::default(), 0).unwrap();
            assert_eq!(value.type_name, "Foo");
            assert!(!value.is_static);
        }
    }
}
