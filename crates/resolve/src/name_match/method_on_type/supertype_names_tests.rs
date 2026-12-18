// codechi:test rit
//! The supertypes a type name has, by name.

use super::supertype_names::supertype_names;
use crate::swift::type_visibility::SwiftMemo;
use crate::test_support::swift_project;
use ::resolve_base::{context::{MemoryContext, ResolutionContext}, test_support::node};
use ::shared::{Language, Node, NodeKind};
use std::cell::Cell;
use std::path::PathBuf;

#[test]
fn zut_scala_module_bears_supertypes() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("Foo", NodeKind::Module, "Foo", "Foo", "a.scala", Language::Scala, 1));
    ctx.add_node(node("Bar", NodeKind::Trait, "Bar", "Bar", "a.scala", Language::Scala, 2));
    ctx.record_supertype("Foo", "Bar");
    assert_eq!(supertype_names("Foo", Language::Scala, &ctx, &SwiftMemo::default()), ["Bar"]);
}

struct CountingContext {
    inner: MemoryContext,
    reads: Cell<usize>,
}

impl ResolutionContext for CountingContext {
    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> { self.inner.get_nodes_in_file(path) }
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.reads.set(self.reads.get() + 1);
        self.inner.get_nodes_by_name(name)
    }
    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> { self.inner.get_nodes_by_qualified_name(name) }
    fn get_node_by_id(&self, id: &str) -> Option<Node> { self.inner.get_node_by_id(id) }
    fn get_all_files(&self) -> Vec<String> { self.inner.get_all_files() }
    fn is_indexed_file(&self, path: &str) -> bool { self.inner.is_indexed_file(path) }
    fn read_file(&self, path: &str) -> Option<String> { self.inner.read_file(path) }
    fn file_exists(&self, path: &str) -> bool { self.inner.file_exists(path) }
    fn is_directory(&self, path: &str) -> bool { self.inner.is_directory(path) }
    fn list_directories(&self, path: &str) -> Vec<String> { self.inner.list_directories(path) }
    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> { self.inner.get_supertype_nodes(id) }
    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> { self.inner.get_unresolved_supertype_names(id) }
    fn project_root(&self) -> Option<PathBuf> { self.inner.project_root() }
    fn supertype_generation(&self) -> u64 { self.inner.supertype_generation() }
}

fn class_graph() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for id in ["A", "B", "C"] {
        ctx.add_node(node(id, NodeKind::Class, id, id, "a.scala", Language::Scala, 1));
    }
    ctx.record_supertype("A", "B");
    ctx
}

#[test]
fn zut_non_scala_module_does_not_bear_supertypes() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("Foo", NodeKind::Module, "Foo", "Foo", "a.rb", Language::Ruby, 1));
    ctx.add_node(node("Bar", NodeKind::Class, "Bar", "Bar", "a.rb", Language::Ruby, 2));
    ctx.record_supertype("Foo", "Bar");
    assert_eq!(supertype_names("Foo", Language::Ruby, &ctx, &SwiftMemo::default()), Vec::<String>::new());
}

#[test]
fn zut_memo_hit_avoids_name_reads() {
    let ctx = CountingContext { inner: class_graph(), reads: Cell::new(0) };
    let memo = SwiftMemo::default();
    let first = supertype_names("A", Language::Scala, &ctx, &memo);
    let reads = ctx.reads.get();
    assert!(reads > 0);
    let second = supertype_names("A", Language::Scala, &ctx, &memo);
    assert_eq!(ctx.reads.get(), reads);
    assert_eq!(first, ["B"]);
    assert_eq!(second, ["B"]);
    assert_eq!(second, supertype_names("A", Language::Scala, &ctx, &SwiftMemo::default()));
}

#[test]
fn zut_memo_invalidates_after_record_supertype() {
    let ctx = class_graph();
    let memo = SwiftMemo::default();
    assert_eq!(supertype_names("A", Language::Scala, &ctx, &memo), ["B"]);
    ctx.record_supertype("A", "C");
    assert_eq!(supertype_names("A", Language::Scala, &ctx, &memo), ["B", "C"]);
}

#[test]
fn zut_memo_keys_include_language_and_type_name() {
    let mut ctx = class_graph();
    ctx.add_node(node("ruby-a", NodeKind::Class, "A", "A", "a.rb", Language::Ruby, 1));
    ctx.add_node(node("ruby-d", NodeKind::Class, "D", "D", "a.rb", Language::Ruby, 2));
    ctx.record_supertype("ruby-a", "ruby-d");
    ctx.record_supertype("B", "C");
    let memo = SwiftMemo::default();
    assert_eq!(supertype_names("A", Language::Scala, &ctx, &memo), ["B"]);
    assert_eq!(supertype_names("A", Language::Ruby, &ctx, &memo), ["D"]);
    assert_eq!(supertype_names("B", Language::Scala, &ctx, &memo), ["C"]);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_resolved_supertypes_of_every_declaration_of_the_name() {
    let ctx = swift_project(&[(
        "Sources/A/T.swift",
        "class Base {}\nprotocol Marker {}\nclass Leaf: Base {}\nextension Leaf: Marker {}\n",
    )]);
    let memo = SwiftMemo::default();
    assert_eq!(
        supertype_names("Leaf", Language::Swift, &ctx, &memo),
        ["Base", "Marker"]
    );
    assert!(supertype_names("Base", Language::Swift, &ctx, &memo).is_empty());
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_conformance_to_a_type_the_project_only_extends_counts() {
    let ctx = swift_project(&[
        (
            "App/Card.swift",
            "import SwiftUI\nextension View {\n    func cardStyle() -> some View { padding() }\n}\n",
        ),
        (
            "App/Home.swift",
            "import SwiftUI\nstruct HomeView: View {\n    var body: some View { Text(\"a\") }\n}\n",
        ),
    ]);
    let memo = SwiftMemo::default();
    assert_eq!(
        supertype_names("HomeView", Language::Swift, &ctx, &memo),
        ["View"]
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn another_languages_type_of_the_name_is_not_asked() {
    let ctx = swift_project(&[("Sources/A/T.swift", "class Base {}\nclass Leaf: Base {}\n")]);
    let memo = SwiftMemo::default();
    assert!(supertype_names("Leaf", Language::Kotlin, &ctx, &memo).is_empty());
}
