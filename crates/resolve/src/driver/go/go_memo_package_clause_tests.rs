// codechi:test rit
use std::cell::RefCell;
use std::collections::HashMap;

use super::GoMemo;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::shared::Node;

#[derive(Default)]
struct CountingContext {
    memory: MemoryContext,
    reads: RefCell<HashMap<String, usize>>,
}

impl ResolutionContext for CountingContext {
    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> { self.memory.get_nodes_in_file(path) }
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> { self.memory.get_nodes_by_name(name) }
    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> { self.memory.get_nodes_by_qualified_name(name) }
    fn get_node_by_id(&self, id: &str) -> Option<Node> { self.memory.get_node_by_id(id) }
    fn get_all_files(&self) -> Vec<String> { self.memory.get_all_files() }
    fn is_indexed_file(&self, path: &str) -> bool { self.memory.is_indexed_file(path) }
    fn read_file(&self, path: &str) -> Option<String> {
        *self.reads.borrow_mut().entry(path.to_owned()).or_default() += 1;
        self.memory.read_file(path)
    }
    fn file_exists(&self, path: &str) -> bool { self.memory.file_exists(path) }
    fn is_directory(&self, path: &str) -> bool { self.memory.is_directory(path) }
    fn list_directories(&self, path: &str) -> Vec<String> { self.memory.list_directories(path) }
    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> { self.memory.get_supertype_nodes(id) }
    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> { self.memory.get_unresolved_supertype_names(id) }
}

/// Fork name-matcher.ts:26373-26390: skip build constraints and block comments.
#[test]
fn zut_go_route_package_gate_clause_after_comments() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.go", "//go:build linux\n/*\npackage wrong\n*/\npackage foo\n");
    assert_eq!(GoMemo::default().package_clause(&ctx, "a.go").as_deref(), Some("foo"));
}

/// Fork name-matcher.ts:26373-26390: missing files have no package clause.
#[test]
fn zut_go_route_package_gate_clause_unreadable() {
    assert_eq!(GoMemo::default().package_clause(&MemoryContext::default(), "missing.go"), None);
}

/// Fork name-matcher.ts:26373-26390: a readable file without a clause has no package name.
#[test]
fn zut_go_route_package_gate_clause_absent() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.go", "// no package\nfunc f() {}\n");
    assert_eq!(GoMemo::default().package_clause(&ctx, "a.go"), None);
}

/// Fork name-matcher.ts:26369-26372: memoise both found and missing clauses.
#[test]
fn zut_go_route_package_gate_clause_memoizes_some_and_none() {
    let mut ctx = CountingContext::default();
    ctx.memory.add_file("a.go", "package foo\n");
    ctx.memory.add_file("empty.go", "// no clause\n");
    let memo = GoMemo::default();
    for (path, expected) in [("a.go", Some("foo")), ("empty.go", None), ("missing.go", None)] {
        assert_eq!(memo.package_clause(&ctx, path).as_deref(), expected);
        assert_eq!(memo.package_clause(&ctx, path).as_deref(), expected);
        assert_eq!(ctx.reads.borrow().get(path), Some(&1), "{path}");
    }
}
