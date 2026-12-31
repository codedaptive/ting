// codechi:test rit
//! Fork `name-matcher.ts:5166-5172`: `nearestDartMembers`.

use super::nearest_dart_members::nearest_dart_members;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn kept(candidates: Vec<Node>) -> Vec<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("lib/cubit.dart", "class Cubit extends BlocBase {\n  void run() { emit(); }\n}\n");
    ctx.add_file("lib/bloc_base.dart", "class BlocBase implements Emittable {\n  void emit() {}\n}\n");
    ctx.add_node(node("cubit", NodeKind::Class, "Cubit", "Cubit", "lib/cubit.dart", Language::Dart, 1));
    ctx.add_node(node("base", NodeKind::Class, "BlocBase", "BlocBase", "lib/bloc_base.dart", Language::Dart, 1));
    let r = uref("caller", "emit", EdgeKind::Calls.into(), "lib/cubit.dart", Language::Dart, 2);
    nearest_dart_members(candidates, &r, &ctx).into_iter().map(|n| n.id).collect()
}

fn method(id: &str, qualified: &str, file: &str) -> Node {
    node(id, NodeKind::Method, "emit", qualified, file, Language::Dart, 2)
}

#[test]
fn dart_the_nearest_owner_wins_and_non_members_stay() {
    let candidates = vec![
        method("interface", "Emittable::emit", "lib/emittable.dart"),
        method("implementation", "BlocBase::emit", "lib/bloc_base.dart"),
        node("function", NodeKind::Function, "emit", "emit", "lib/emit.dart", Language::Dart, 1),
    ];
    assert_eq!(kept(candidates), vec!["implementation".to_owned(), "function".to_owned()]);
}

#[test]
fn dart_a_single_member_is_left_alone() {
    assert_eq!(kept(vec![method("interface", "Emittable::emit", "lib/emittable.dart")]), vec!["interface".to_owned()]);
}
