// codechi:test rit
use super::dart_member_of;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn decl(id: &str, name: &str, path: &str) -> Node {
    node(id, NodeKind::Class, name, name, path, Language::Dart, 1)
}

fn method(id: &str, owner: &str, path: &str) -> Node {
    node(id, NodeKind::Method, "run", &format!("{owner}::run"), path, Language::Dart, 2)
}

fn reference(path: &str) -> ::resolve_base::types::UnresolvedRef {
    uref("caller", "run", EdgeKind::Calls.into(), path, Language::Dart, 3)
}

fn hierarchy() -> MemoryContext {
    let mut ctx = context_of(vec![
        decl("a", "A", "a.dart"), decl("b", "B", "b.dart"),
        decl("x", "Extra", "x.dart"), method("own", "A", "a.dart"),
        method("base", "B", "b.dart"), method("extension", "Extra", "x.dart"),
    ]);
    ctx.add_file("a.dart", "class A extends B {\n void run() {}\n}\n");
    ctx.add_file("b.dart", "class B {\n void run() {}\n}\n");
    ctx.add_file("x.dart", "extension Extra on B {\n void run() {}\n}\n");
    ctx
}

mod integration {
    use super::*;

    #[test]
    fn zit_nearest_instance_beats_inherited_and_extension() {
        let ctx = hierarchy();
        let found = super::dart_member_of("A", "run", &reference("x.dart"), &ctx, &ExactNameMemo::default(), &|_| true, 0).unwrap();
        assert_eq!(found.0.id, "own");
        assert!(!found.1);
    }

    #[test]
    fn zit_super_skips_own_member_but_inherited_beats_extension() {
        let ctx = hierarchy();
        let found = super::dart_member_of("A", "run", &reference("x.dart"), &ctx, &ExactNameMemo::default(), &|_| true, 1).unwrap();
        assert_eq!(found.0.id, "base");
        assert!(!found.1);
    }

    #[test]
    fn zit_unnamed_extension_visible_only_in_its_library() {
        let mut owner = decl("x", "Anon", "lib/part.dart");
        owner.start_line = 2;
        let mut member = method("m", "Anon", "lib/part.dart");
        member.start_line = 3;
        let mut ctx = context_of(vec![decl("a", "A", "a.dart"), owner, member]);
        ctx.add_file("pubspec.yaml", "name: app\n");
        ctx.add_file("a.dart", "class A {}\n");
        ctx.add_file("lib/main.dart", "part 'part.dart';\n");
        ctx.add_file("lib/part.dart", "part of 'main.dart';\nextension on A {\n void run() {}\n}\n");
        ctx.add_file("other.dart", "void f() {}\n");
        let memo = ExactNameMemo::default();
        let same = super::dart_member_of("A", "run", &reference("lib/main.dart"), &ctx, &memo, &|_| true, 0).unwrap();
        assert_eq!(same.0.id, "m");
        assert!(same.1);
        assert!(super::dart_member_of("A", "run", &reference("other.dart"), &ctx, &memo, &|_| true, 0).is_none());
    }

    #[test]
    fn zit_universal_extension_only_applies_to_project_type() {
        let mut ctx = context_of(vec![decl("a", "A", "a.dart"), decl("x", "All", "x.dart"), method("m", "All", "x.dart")]);
        ctx.add_file("a.dart", "class A {}\n");
        ctx.add_file("x.dart", "extension All<T> on T {\n void run() {}\n}\n");
        let memo = ExactNameMemo::default();
        let found = super::dart_member_of("A", "run", &reference("a.dart"), &ctx, &memo, &|_| true, 0).unwrap();
        assert_eq!(found.0.id, "m");
        assert!(found.1);
        assert!(super::dart_member_of("List", "run", &reference("a.dart"), &ctx, &memo, &|_| true, 0).is_none());
    }

    #[test]
    fn zit_ties_prefer_call_file_then_nearest_directory() {
        let nodes = vec![method("far", "A", "other/a.dart"), method("near", "A", "lib/sub/a.dart"), method("own", "A", "lib/sub/call.dart")];
        let ctx = context_of(nodes);
        let memo = ExactNameMemo::default();
        let own = super::dart_member_of("A", "run", &reference("lib/sub/call.dart"), &ctx, &memo, &|_| true, 0).unwrap();
        assert_eq!(own.0.id, "own");
        let near = super::dart_member_of("A", "run", &reference("lib/sub/else.dart"), &ctx, &memo, &|n| n.id != "own", 0).unwrap();
        assert_eq!(near.0.id, "near");
    }
}
