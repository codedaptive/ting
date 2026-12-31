// codechi:test rit
//! Fork `name-matcher.ts:5137-5158`: the types around a Dart site by supertype distance, at most 40.

use std::collections::HashMap;

use super::dart_hierarchy_at::dart_hierarchy_at;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn site(line: u32) -> ::resolve_base::types::UnresolvedRef {
    uref("caller", "emit", EdgeKind::Calls.into(), "main.dart", Language::Dart, line)
}

fn class(ctx: &mut MemoryContext, file: &str, name: &str, source: &str) {
    ctx.add_file(file, source);
    ctx.add_node(node(name, NodeKind::Class, name, name, file, Language::Dart, 1));
}

#[test]
fn the_enclosing_class_and_its_supertypes_by_distance() {
    let mut ctx = MemoryContext::default();
    class(&mut ctx, "main.dart", "MyCubit", "class MyCubit extends Cubit<int> {\n  void run() { emit(1); }\n}\n");
    class(&mut ctx, "cubit.dart", "Cubit", "abstract class Cubit<S> extends BlocBase<S> implements Emittable {}\n");
    let expected: HashMap<String, u32> =
        [("MyCubit", 0), ("Cubit", 1), ("BlocBase", 2), ("Emittable", 2)].map(|(n, d)| (n.to_owned(), d)).into();
    assert_eq!(dart_hierarchy_at(&site(2), &ctx), expected);
}

#[test]
fn the_nearer_distance_wins_for_a_type_reached_twice() {
    let mut ctx = MemoryContext::default();
    class(&mut ctx, "main.dart", "A", "class A extends B implements C {\n  void run() { emit(1); }\n}\n");
    class(&mut ctx, "b.dart", "B", "class B implements C {}\n");
    assert_eq!(dart_hierarchy_at(&site(2), &ctx).get("C"), Some(&1));
}

#[test]
fn outside_any_type_it_is_empty() {
    let mut ctx = MemoryContext::default();
    class(&mut ctx, "main.dart", "A", "class A {}\n\n\n\n\n\n\n\n\n\n\n\nvoid main() { emit(1); }\n");
    assert!(dart_hierarchy_at(&site(13), &ctx).is_empty());
}

#[test]
fn the_walk_records_at_most_40_types() {
    let mut ctx = MemoryContext::default();
    class(&mut ctx, "main.dart", "T0", "class T0 extends T1 {\n  void run() { emit(1); }\n}\n");
    for i in 1..80 {
        class(&mut ctx, &format!("t{i}.dart"), &format!("T{i}"), &format!("class T{i} extends T{} {{}}\n", i + 1));
    }
    let found = dart_hierarchy_at(&site(2), &ctx);
    assert_eq!((found.len(), found.get("T39"), found.get("T40")), (40, Some(&39), None));
}
