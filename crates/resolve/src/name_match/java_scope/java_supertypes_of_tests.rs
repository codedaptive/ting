// codechi:test rit
//! Supertype names read from Java declarations (fork `name-matcher.ts:5021-5043`).

use super::java_supertypes_of::java_supertypes_of;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, Node, NodeKind};

fn java_type(name: &str, kind: NodeKind, file: &str, line: u32) -> Node {
    node(&format!("{file}:{name}"), kind, name, name, file, Language::Java, line)
}

fn project(file: &str, source: &str, nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = context_of(nodes);
    ctx.add_file(file, source);
    ctx
}

#[test]
fn extends_and_implements_give_last_segments_without_generics() {
    let ctx = project(
        "B.java",
        "class B extends pkg.A<Map<String, X>> implements a.b.I, J<T> {\n}\n",
        vec![java_type("B", NodeKind::Class, "B.java", 1)],
    );
    assert_eq!(java_supertypes_of("B", &ctx), ["A", "I", "J"]);
}

/// The fork's generics pattern (5036) removes two levels of nesting; a third leaves the outer argument's name behind.
#[test]
fn three_levels_of_generics_leave_the_outer_argument() {
    let ctx = project(
        "B.java",
        "class B extends A<Map<String, List<X>>> {\n}\n",
        vec![java_type("B", NodeKind::Class, "B.java", 1)],
    );
    assert_eq!(java_supertypes_of("B", &ctx), ["A", "Map"]);
}

#[test]
fn a_header_wrapped_over_six_lines_is_read_whole() {
    let source = "package p;\npublic class B\n    extends A\n    implements I,\n        J\n{\n}\n";
    let ctx = project("B.java", source, vec![java_type("B", NodeKind::Class, "B.java", 2)]);
    assert_eq!(java_supertypes_of("B", &ctx), ["A", "I", "J"]);
}

#[test]
fn a_brace_past_the_sixth_line_leaves_no_clause() {
    let source = "class B\n extends A\n\n\n\n\n{\n}\n";
    let ctx = project("B.java", source, vec![java_type("B", NodeKind::Class, "B.java", 1)]);
    assert_eq!(java_supertypes_of("B", &ctx), Vec::<String>::new());
}

#[test]
fn an_interface_extending_several_interfaces_names_each() {
    let ctx = project(
        "I.java",
        "interface I extends J, K {\n}\n",
        vec![java_type("I", NodeKind::Interface, "I.java", 1)],
    );
    assert_eq!(java_supertypes_of("I", &ctx), ["J", "K"]);
}

#[test]
fn every_java_declaration_of_the_name_counts_and_others_do_not() {
    let mut ctx = project("one/B.java", "class B extends A {}\n", vec![java_type("B", NodeKind::Class, "one/B.java", 1)]);
    ctx.add_file("two/B.java", "class B implements I {}\n");
    ctx.add_node(java_type("B", NodeKind::Class, "two/B.java", 1));
    ctx.add_file("B.kt", "class B extends K {}\n");
    ctx.add_node(node("kt:B", NodeKind::Class, "B", "B", "B.kt", Language::Kotlin, 1));
    ctx.add_file("m/B.java", "void B() extends M {}\n");
    ctx.add_node(java_type("B", NodeKind::Method, "m/B.java", 1));
    let mut names = java_supertypes_of("B", &ctx);
    names.sort();
    assert_eq!(names, ["A", "I"]);
}

#[test]
fn a_type_without_a_clause_or_a_readable_file_has_none() {
    let mut ctx = project("A.java", "class A {\n}\n", vec![java_type("A", NodeKind::Class, "A.java", 1)]);
    ctx.add_node(java_type("A", NodeKind::Class, "missing/A.java", 1));
    assert_eq!(java_supertypes_of("A", &ctx), Vec::<String>::new());
    assert_eq!(java_supertypes_of("Nowhere", &ctx), Vec::<String>::new());
}

#[test]
fn a_word_merely_containing_extends_does_not_open_a_clause() {
    let ctx = project("B.java", "class Bextends A {\n}\n", vec![java_type("B", NodeKind::Class, "B.java", 1)]);
    assert_eq!(java_supertypes_of("B", &ctx), Vec::<String>::new());
}
