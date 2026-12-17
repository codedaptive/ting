// codechi:test rit
//! Which declarations another file can name (fork `isVisibleAcrossFiles`, its all-language, Objective-C and
//! `PRIVATE_IS_FILE_LOCAL` clauses).

use std::cell::RefCell;
use std::collections::HashMap;

use super::is_visible_across_files::is_visible_across_files;
use crate::driver::go::GoMemo;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::Visibility;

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

fn decl(kind: NodeKind, name: &str, file: &str, language: Language) -> Node {
    node(name, kind, name, name, file, language, 1)
}

fn call(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, language, 3)
}

#[test]
fn zut_go_route_package_gate_rejects_unexported_function_in_another_directory() {
    // Fork name-matcher.ts:4141.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux_test.go", "package chi\nfunc testHandler() {}\n");
    ctx.add_file("middleware/value_test.go", "package middleware\nfunc use() { testHandler() }\n");
    let target = decl(NodeKind::Function, "testHandler", "mux_test.go", Language::Go);
    assert!(!is_visible_across_files(
        &target, &call("testHandler", "middleware/value_test.go", Language::Go), &ctx, &GoMemo::default()
    ));
}

mod integration {
    use super::*;
    use crate::driver::ReferenceResolver;

    #[test]
    fn zit_go_route_package_gate_resolver_rejects_unexported_but_keeps_exported() {
        // Fork name-matcher.ts:4141, reached through the resolver.
        let mut ctx = MemoryContext::default();
        ctx.add_file("mux_test.go", "package chi\nfunc testHandler() {}\nfunc TestHandler() {}\n");
        ctx.add_file("middleware/value_test.go", "package middleware\nfunc use() { testHandler(); TestHandler() }\n");
        ctx.add_node(decl(NodeKind::Function, "testHandler", "mux_test.go", Language::Go));
        ctx.add_node(decl(NodeKind::Function, "TestHandler", "mux_test.go", Language::Go));
        ctx.add_node(decl(NodeKind::Function, "caller", "middleware/value_test.go", Language::Go));
        let resolver = ReferenceResolver::new(&ctx);
        let mut lower = call("testHandler", "middleware/value_test.go", Language::Go);
        lower.line = 2;
        lower.column = 13;
        let mut upper = call("TestHandler", "middleware/value_test.go", Language::Go);
        upper.line = 2;
        upper.column = 28;
        assert_eq!(resolver.resolve_one(&lower).map(|r| r.target_node_id), None);
        assert_eq!(resolver.resolve_one(&upper).map(|r| r.target_node_id).as_deref(), Some("TestHandler"));
    }

    /// Tessera's per-`GoMemo` rule (the fork's memo is per context, name-matcher.ts:26365-26372): two calls with one
    /// `GoMemo` read the target file's clause once.
    #[test]
    fn zit_go_route_package_gate_visible_across_files_shares_the_callers_memo() {
        let mut ctx = CountingContext::default();
        let target_file = "pkg/target.go";
        ctx.memory.add_file(target_file, "package example\nfunc hidden() {}\n");
        ctx.memory.add_file("pkg/caller.go", "package example\nfunc caller() { hidden() }\n");
        let target = decl(NodeKind::Function, "hidden", target_file, Language::Go);
        let reference = call("hidden", "pkg/caller.go", Language::Go);
        let memo = GoMemo::default();

        assert!(is_visible_across_files(&target, &reference, &ctx, &memo));
        assert!(is_visible_across_files(&target, &reference, &ctx, &memo));
        assert_eq!(ctx.reads.borrow().get(target_file), Some(&1));
    }
}

fn private(mut n: Node) -> Node {
    n.visibility = Some(Visibility::Private);
    n
}

#[test]
fn zut_a_private_swift_declaration_only_from_its_own_file() {
    let ctx = MemoryContext::default();
    let f = private(decl(
        NodeKind::Function,
        "reset",
        "App/Store.swift",
        Language::Swift,
    ));
    assert!(!is_visible_across_files(
        &f,
        &call("reset", "App/View.swift", Language::Swift),
        &ctx,
        &GoMemo::default()
    ));
    assert!(is_visible_across_files(
        &f,
        &call("reset", "App/Store.swift", Language::Swift),
        &ctx,
        &GoMemo::default()
    ));
    let open = decl(
        NodeKind::Function,
        "reset",
        "App/Store.swift",
        Language::Swift,
    );
    assert!(is_visible_across_files(
        &open,
        &call("reset", "App/View.swift", Language::Swift),
        &ctx,
        &GoMemo::default()
    ));
}

#[test]
fn zut_private_is_file_local_in_every_language_of_the_forks_set_only() {
    let ctx = MemoryContext::default();
    for (language, file) in [
        (Language::Kotlin, "a/Prefs.kt"),
        (Language::Java, "a/Prefs.java"),
        (Language::Csharp, "a/Prefs.cs"),
        (Language::Scala, "a/Prefs.scala"),
        (Language::Php, "a/Prefs.php"),
    ] {
        let m = private(decl(NodeKind::Method, "apply", file, language));
        assert!(
            !is_visible_across_files(&m, &call("apply", "b/Use.x", language), &ctx, &GoMemo::default()),
            "{language:?}"
        );
    }
    // A TypeScript `private` member is no file-local declaration (its ES-module rules are the TypeScript/JS
    // import resolution's).
    let ts = private(decl(
        NodeKind::Method,
        "apply",
        "a/prefs.ts",
        Language::Typescript,
    ));
    assert!(is_visible_across_files(
        &ts,
        &call("apply", "b/use.ts", Language::Typescript),
        &ctx,
        &GoMemo::default()
    ));
}

#[test]
fn zut_a_test_suites_declaration_only_from_test_code() {
    let ctx = MemoryContext::default();
    let record = decl(
        NodeKind::Class,
        "Record",
        "test/functional/entity/Record.ts",
        Language::Typescript,
    );
    assert!(!is_visible_across_files(
        &record,
        &call("Record", "src/columns.ts", Language::Typescript),
        &ctx,
        &GoMemo::default()
    ));
    assert!(is_visible_across_files(
        &record,
        &call(
            "Record",
            "test/functional/record.test.ts",
            Language::Typescript
        ),
        &ctx,
        &GoMemo::default()
    ));
    let stub = decl(
        NodeKind::Function,
        "stubConnection",
        "src/testing/stub.ts",
        Language::Typescript,
    );
    assert!(is_visible_across_files(
        &stub,
        &call("stubConnection", "src/columns.ts", Language::Typescript),
        &ctx,
        &GoMemo::default()
    ));
}

#[test]
fn zut_a_minified_scripts_declaration_only_from_its_own_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("static/js/vendor.min.js", "function $(e){return e}\n");
    let dollar = decl(
        NodeKind::Function,
        "$",
        "static/js/vendor.min.js",
        Language::Javascript,
    );
    assert!(!is_visible_across_files(
        &dollar,
        &call("$", "static/js/app.js", Language::Javascript),
        &ctx,
        &GoMemo::default()
    ));
    assert!(is_visible_across_files(
        &dollar,
        &call("$", "static/js/vendor.min.js", Language::Javascript),
        &ctx,
        &GoMemo::default()
    ));
}

#[test]
fn zut_an_objc_source_files_own_globals_and_c_types_stay_its_own() {
    let ctx = MemoryContext::default();
    let lock = decl(
        NodeKind::Struct,
        "Lock",
        "runtime/synchronized.m",
        Language::Objc,
    );
    assert!(!is_visible_across_files(
        &lock,
        &call("Lock", "runtime/amiga.m", Language::Objc),
        &ctx,
        &GoMemo::default()
    ));
    let header = decl(
        NodeKind::Variable,
        "OFStdOut",
        "src/OFStdIOStream.h",
        Language::Objc,
    );
    assert!(is_visible_across_files(
        &header,
        &call("OFStdOut", "src/main.m", Language::Objc),
        &ctx,
        &GoMemo::default()
    ));
    let class = decl(
        NodeKind::Class,
        "OFLock",
        "runtime/synchronized.m",
        Language::Objc,
    );
    assert!(is_visible_across_files(
        &class,
        &call("OFLock", "runtime/amiga.m", Language::Objc),
        &ctx,
        &GoMemo::default()
    ));
}
