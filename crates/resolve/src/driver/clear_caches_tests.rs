// codechi:test rit
//! `clear_caches` drops what the resolver read from the graph.

use std::cell::RefCell;
use std::collections::HashMap;

use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

#[test]
fn a_changed_graph_is_read_again_after_clearing() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("t.ts", "export class T {}\n");
    ctx.add_file("w.ts", "export function wrap<T>(x: T) {}\n");
    ctx.add_node(node(
        "T",
        NodeKind::Class,
        "T",
        "t.ts::T",
        "t.ts",
        Language::Typescript,
        1,
    ));
    let mut wrap = node(
        "wrap",
        NodeKind::Function,
        "wrap",
        "w.ts::wrap",
        "w.ts",
        Language::Typescript,
        1,
    );
    wrap.end_line = 1;
    ctx.add_node(wrap);
    let r = uref(
        "wrap",
        "T",
        ReferenceKind::Edge(EdgeKind::References),
        "w.ts",
        Language::Typescript,
        1,
    );
    let mut resolver = ReferenceResolver::new(&ctx);
    assert!(resolver.resolve_one(&r).is_none());
    assert_eq!(resolver.type_parameters.declared.lock().unwrap().len(), 1);
    resolver.clear_caches();
    assert!(resolver.type_parameters.declared.lock().unwrap().is_empty());
}

/// Clearing gives the resolver a new run, so the per-thread memos of its earlier run are not read.
#[test]
fn clearing_gives_the_resolver_a_new_run() {
    let ctx = MemoryContext::default();
    let mut resolver = ReferenceResolver::new(&ctx);
    let before = resolver.run;
    resolver.clear_caches();
    assert_ne!(resolver.run, 0);
    assert_ne!(resolver.run, before);
}

// Fork index.ts:3909-3927: a Razor file's `@using` namespaces are kept per file once read;
// `clear_caches` forgets them.
#[test]
fn a_razor_files_usings_are_forgotten_after_clearing() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Pages/Index.razor", "@using Lib.Models\n");
    let widget = "Lib.Models::Widget";
    ctx.add_node(node("widget", NodeKind::Class, "Widget", widget, "Lib.cs", Language::Csharp, 1));
    let kind = ReferenceKind::Edge(EdgeKind::References);
    let r = uref("page", "Widget", kind, "Pages/Index.razor", Language::Razor, 1);
    let mut resolver = ReferenceResolver::new(&ctx);
    assert_eq!(resolver.resolve_one(&r).map(|m| m.target_node_id).as_deref(), Some("widget"));
    assert!(resolver.razor_usings.lock().unwrap().contains_key("Pages/Index.razor"));
    resolver.clear_caches();
    assert!(resolver.razor_usings.lock().unwrap().is_empty());
}

/// A context that counts each path's `read_file` calls.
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

    /// Every path's `read_file` calls so far, and the `get_all_files` calls.
    fn counts(&self) -> (HashMap<String, usize>, usize) {
        (self.reads.borrow().clone(), *self.listings.borrow())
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

mod integration {
    use super::*;

    /// The type a C struct in `a.h` declares a member with, written on `line`.
    fn c_member_type(resolver: &ReferenceResolver<'_>, name: &str, line: u32) -> Option<String> {
        let kind = ReferenceKind::Edge(EdgeKind::References);
        let r = uref("holder", name, kind, "a.h", Language::C, line);
        resolver.resolve_one(&r).map(|m| m.target_node_id)
    }

    // Fork cpp-supertypes.ts:466-473 (`USINGS`), cpp-type-aliases.ts:390-401 (`BASES`,
    // `TEMPLATE_PARAMETERS`) and c-macro-renames.ts:31-35, :58-73 (the header pass): each is read
    // once per context until its clear. Two member types of one struct read `a.h` four times, once
    // for each memo (its `using`s, the holder's bases, the holder's template parameters, the header
    // pass for macro renames); `clear_caches` forgets all four, so one more member type reads it
    // four times again.
    #[test]
    fn zit_the_cpp_file_reads_are_kept_until_its_caches_clear() {
        let mut ctx = CountingContext::default();
        let header = "struct T;\nstruct U;\nstruct Owner { struct T *t; struct U *u; };\n";
        ctx.memory.add_file("a.h", header);
        ctx.memory.add_node(node("T", NodeKind::Struct, "T", "T", "a.h", Language::C, 1));
        ctx.memory.add_node(node("U", NodeKind::Struct, "U", "U", "a.h", Language::C, 2));
        let holder = node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::C, 3);
        ctx.memory.add_node(holder);
        let mut resolver = ReferenceResolver::new(&ctx);
        assert_eq!(c_member_type(&resolver, "T", 3).as_deref(), Some("T"));
        assert_eq!(c_member_type(&resolver, "U", 3).as_deref(), Some("U"));
        assert_eq!(ctx.reads("a.h"), 4);
        resolver.clear_caches();
        assert_eq!(c_member_type(&resolver, "U", 3).as_deref(), Some("U"));
        assert_eq!(ctx.reads("a.h"), 8);
    }

    // Fork cpp-includers.ts:46-48 and cpp-macro-visibility.ts:63-65: the includer index and the
    // preprocessor walk are kept for the context until their clear, beside the memos above. A
    // member type a header's macro renames, through the header its file includes, reads them all;
    // asking again reads nothing, and after `clear_caches` the same ask reads each file and lists
    // the files exactly as often as the first ask did.
    #[test]
    fn zit_the_cpp_include_and_macro_reads_are_kept_until_its_caches_clear() {
        let mut ctx = CountingContext::default();
        let files = [
            ("m.h", "#define T Real\nstruct Real {};\n"),
            ("a.c", "#include \"m.h\"\nstruct Box {\n  T *p;\n};\n"),
        ];
        for (path, text) in files {
            ctx.memory.add_file(path, text);
            ctx.memory.add_node(node(path, NodeKind::File, path, path, path, Language::C, 1));
        }
        let mut include = node("a.c:0", NodeKind::Import, "m.h", "m.h", "a.c", Language::C, 1);
        include.signature = Some("#include \"m.h\"".into());
        ctx.memory.add_node(include);
        ctx.memory.add_node(node("real", NodeKind::Struct, "Real", "Real", "m.h", Language::C, 2));
        ctx.memory.add_node(node("holder", NodeKind::Struct, "Box", "Box", "a.c", Language::C, 2));
        let kind = ReferenceKind::Edge(EdgeKind::References);
        let r = uref("holder", "T", kind, "a.c", Language::C, 3);
        // The target, each path's reads and the listings one resolve makes (framework detection in
        // `new` is not one).
        let resolve = |resolver: &ReferenceResolver<'_>| {
            let (before, listed_before) = ctx.counts();
            let target = resolver.resolve_one(&r).map(|m| m.target_node_id);
            let (after, listed_after) = ctx.counts();
            let reads: HashMap<String, usize> = after
                .into_iter()
                .map(|(path, n)| (n - before.get(&path).copied().unwrap_or(0), path))
                .filter_map(|(read, path)| (read > 0).then_some((path, read)))
                .collect();
            (target, reads, listed_after - listed_before)
        };
        let mut resolver = ReferenceResolver::new(&ctx);
        let first = resolve(&resolver);
        assert_eq!(first.0.as_deref(), Some("real"));
        assert!(first.1.contains_key("m.h") && first.1.contains_key("a.c") && first.2 > 0);
        assert_eq!(resolve(&resolver), (first.0.clone(), HashMap::new(), 0));
        resolver.clear_caches();
        assert_eq!(resolve(&resolver), first);
    }
}
