//! `clear_caches` drops what the resolver read from the graph.

use std::cell::RefCell;
use std::collections::HashMap;

use resolve_driver::ReferenceResolver;
use ::resolve_base_model::context::MemoryContext;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::test_support::node;
use ::resolve_base_model::test_support::uref;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

#[derive(Default)]
struct CountingContext {
    memory: MemoryContext,
    reads: RefCell<HashMap<String, usize>>,
    listings: RefCell<usize>,
}

impl CountingContext {
    fn reads(&self, path: &str) -> usize {
        self.reads.borrow().get(path).copied().unwrap_or(0)
    }

}

impl ResolutionContext for CountingContext {
    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
        self.memory.get_nodes_in_file(path)
    }
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.memory.get_nodes_by_name(name)
    }
    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
        self.memory.get_nodes_by_qualified_name(name)
    }
    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.memory.get_node_by_id(id)
    }
    fn get_all_files(&self) -> Vec<String> {
        *self.listings.borrow_mut() += 1;
        self.memory.get_all_files()
    }
    fn is_indexed_file(&self, path: &str) -> bool {
        self.memory.is_indexed_file(path)
    }
    fn read_file(&self, path: &str) -> Option<String> {
        *self.reads.borrow_mut().entry(path.to_owned()).or_default() += 1;
        self.memory.read_file(path)
    }
    fn file_exists(&self, path: &str) -> bool {
        self.memory.file_exists(path)
    }
    fn is_directory(&self, path: &str) -> bool {
        self.memory.is_directory(path)
    }
    fn list_directories(&self, path: &str) -> Vec<String> {
        self.memory.list_directories(path)
    }
    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
        self.memory.get_supertype_nodes(id)
    }
    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
        self.memory.get_unresolved_supertype_names(id)
    }
}

/// The resolver's answer to a bare PHP call to `name` written on `line` of `main.php`.
fn php_call(resolver: &ReferenceResolver<'_>, name: &str, line: u32) -> Option<String> {
    let kind = ReferenceKind::Edge(EdgeKind::Calls);
    let call = uref("caller", name, kind, "main.php", Language::Php, line);
    resolver.resolve_one(&call).map(|m| m.target_node_id)
}

// Fork 4fdda779 name-matcher.ts:4522-4537, 14626-14627: a bare PHP call reads its line
// (`ref_line`). The resolver's `exact` memo keeps that read for its life, so two calls in one file
// read it once; `clear_caches` forgets it.
#[test]
fn the_resolvers_file_reads_are_shared_until_its_caches_clear() {
    let mut ctx = CountingContext::default();
    ctx.memory.add_file("main.php", "<?php\nredirect($url);\nview('x');\n");
    for name in ["redirect", "view"] {
        let qualified = format!("helpers.php::{name}");
        let (file, language) = ("helpers.php", Language::Php);
        let helper = node(name, NodeKind::Function, name, &qualified, file, language, 1);
        ctx.memory.add_node(helper);
    }
    let mut resolver = ReferenceResolver::new(&ctx);
    assert_eq!(php_call(&resolver, "redirect", 2).as_deref(), Some("redirect"));
    assert_eq!(php_call(&resolver, "view", 3).as_deref(), Some("view"));
    assert_eq!(ctx.reads("main.php"), 1);
    resolver.clear_caches();
    assert_eq!(php_call(&resolver, "view", 3).as_deref(), Some("view"));
    assert_eq!(ctx.reads("main.php"), 2);
}
