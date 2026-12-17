// codechi:test rit
use super::match_dart_chain_link;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    // Fork name-matcher.ts:5404-5405: an instance target carries instance-method and confidence 0.85.
    #[test]
    fn zit_match_instance_target_and_metadata() {
        let source = "class Foo {\n  void run() {}\n  void f() { this.run(); }\n}\n";
        let mut ctx = context_of(vec![
            node("foo", NodeKind::Class, "Foo", "Foo", "a.dart", Language::Dart, 1),
            node("run", NodeKind::Method, "run", "Foo::run", "a.dart", Language::Dart, 2),
        ]);
        ctx.add_file("a.dart", source);
        let mut r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 3);
        r.column = 21;
        let found = super::match_dart_chain_link(&r, &ctx, &ExactNameMemo::default()).unwrap();
        assert_eq!(found.target_node_id, "run");
        assert_eq!(found.confidence, 0.85);
        assert_eq!(found.resolved_by, ResolvedBy::InstanceMethod);
    }

    // Fork name-matcher.ts:5399-5403: a static target carries qualified-name and confidence 0.85.
    #[test]
    fn zit_match_static_target_and_metadata() {
        let source = "class Foo {\n  static void run() {}\n}\nvoid f() { Foo.run(); }\n";
        let mut run = node("run", NodeKind::Method, "run", "Foo::run", "a.dart", Language::Dart, 2);
        run.is_static = Some(true);
        let mut ctx = context_of(vec![node("foo", NodeKind::Class, "Foo", "Foo", "a.dart", Language::Dart, 1), run]);
        ctx.add_file("a.dart", source);
        let mut r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 4);
        r.column = 18;
        let found = super::match_dart_chain_link(&r, &ctx, &ExactNameMemo::default()).unwrap();
        assert_eq!(found.target_node_id, "run");
        assert_eq!(found.confidence, 0.85);
        assert_eq!(found.resolved_by, ResolvedBy::QualifiedName);
    }

    // Fork name-matcher.ts:5394-5396: a receiver with no inferred type stays unresolved.
    #[test]
    fn zit_match_unknown_receiver_returns_none() {
        let source = "void f() { mystery.run(); }\n";
        let mut ctx = context_of(vec![node("run", NodeKind::Method, "run", "Foo::run", "a.dart", Language::Dart, 2)]);
        ctx.add_file("a.dart", source);
        let mut r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        r.column = 22;
        assert!(super::match_dart_chain_link(&r, &ctx, &ExactNameMemo::default()).is_none());
    }
}
