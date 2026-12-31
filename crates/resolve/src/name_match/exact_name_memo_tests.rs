// codechi:test rit
//! Per-resolver exact-name reads.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use crate::name_match::{match_by_exact_name, ExactNameMemo};
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

#[derive(Default)]
struct CountingContext {
    memory: MemoryContext,
    reads: RefCell<HashMap<String, usize>>,
    scans: Cell<usize>,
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
        self.scans.set(self.scans.get() + 1);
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

fn target(
    ctx: &CountingContext,
    memo: &ExactNameMemo,
    language: Language,
    file: &str,
    name: &str,
    kind: EdgeKind,
    line: u32,
    column: u32,
) -> Option<String> {
    let mut r = uref("caller", name, kind.into(), file, language, line);
    r.column = column;
    match_by_exact_name(&r, ctx, &RustMemo::default(), memo, &GoMemo::default()).map(|m| m.target_node_id)
}

fn js_context() -> CountingContext {
    let mut ctx = CountingContext::default();
    ctx.memory.add_file("main.js", "it('one');\ndescribe('two');\n");
    for (name, id) in [("it", "it-function"), ("describe", "describe-function")] {
        ctx.memory.add_node(node(id, NodeKind::Function, name, name, "functions.js", Language::Javascript, 1));
        ctx.memory.add_node(node("property", NodeKind::Property, name, &format!("Spec::{name}"), "main.js", Language::Javascript, 1));
    }
    ctx
}

// Fork 4fdda779 name-matcher.ts:4539-4564, 14621-14625: bare JS calls exclude properties.
#[test]
fn exact_name_memo_shares_bare_call_lines_and_preserves_targets() {
    let ctx = js_context();
    let memo = ExactNameMemo::default();
    for (name, line, expected) in [("it", 1, "it-function"), ("describe", 2, "describe-function"), ("it", 1, "it-function")] {
        assert_eq!(target(&ctx, &memo, Language::Javascript, "main.js", name, EdgeKind::Calls, line, 0).as_deref(), Some(expected));
    }
    assert_eq!(ctx.reads("main.js"), 1);
}

// Fork 4fdda779 name-matcher.ts:5089-5103, 14601: constructor declarations are not bare reference targets.
#[test]
fn exact_name_memo_shares_dart_declaration_lines_and_preserves_targets() {
    let mut ctx = CountingContext::default();
    ctx.memory.add_file("provider.dart", "class Provider {\n  const Provider.value(x);\n  void emit(x) {}\n}\n");
    let mut constructor = node("constructor", NodeKind::Method, "value", "Provider::value", "provider.dart", Language::Dart, 2);
    constructor.start_column = 2;
    let mut method = node("method", NodeKind::Method, "emit", "Provider::emit", "provider.dart", Language::Dart, 3);
    method.start_column = 2;
    ctx.memory.add_node(constructor);
    ctx.memory.add_node(method);
    let memo = ExactNameMemo::default();
    for _ in 0..2 {
        assert_eq!(target(&ctx, &memo, Language::Dart, "main.dart", "value", EdgeKind::References, 1, 0), None);
        assert_eq!(target(&ctx, &memo, Language::Dart, "main.dart", "emit", EdgeKind::References, 1, 0).as_deref(), Some("method"));
    }
    assert_eq!(ctx.reads("provider.dart"), 1);
}

// Fork 4fdda779 name-matcher.ts:7862-7898, 7704-7727: package-object supertypes bring their members into scope.
#[test]
fn exact_name_memo_scans_scala_package_objects_once_and_preserves_targets() {
    let mut ctx = CountingContext::default();
    ctx.memory.add_file("main.scala", "package x\nclass App {\n  def run = foo()\n  def next = bar()\n}\n");
    ctx.memory.add_file("package.scala", "package object x extends Y\n");
    ctx.memory.add_node(node("app", NodeKind::Class, "App", "App", "main.scala", Language::Scala, 2));
    for name in ["foo", "bar"] {
        ctx.memory.add_node(node(name, NodeKind::Method, name, &format!("Y::{name}"), "package.scala", Language::Scala, 1));
    }
    let memo = ExactNameMemo::default();
    for (name, line) in [("foo", 3), ("bar", 4), ("foo", 3)] {
        assert_eq!(target(&ctx, &memo, Language::Scala, "main.scala", name, EdgeKind::Calls, line, 12).as_deref(), Some(name));
    }
    assert_eq!(ctx.reads("package.scala"), 1);
    assert_eq!(ctx.scans.get(), 1);
    memo.clear();
    assert_eq!(target(&ctx, &memo, Language::Scala, "main.scala", "foo", EdgeKind::Calls, 3, 12).as_deref(), Some("foo"));
    assert_eq!(ctx.reads("package.scala"), 2);
    assert_eq!(ctx.scans.get(), 2);
}

// Fork 4fdda779 name-matcher.ts:5000-5019, 14591: a static import brings the owning method into scope.
#[test]
fn exact_name_memo_shares_java_static_import_source() {
    let mut ctx = CountingContext::default();
    ctx.memory.add_file("Main.java", "import static Util.*;\nclass Main { void run() { foo(); bar(); } }\n");
    for name in ["foo", "bar"] {
        ctx.memory.add_node(node(name, NodeKind::Method, name, &format!("Util::{name}"), "Util.java", Language::Java, 1));
    }
    let memo = ExactNameMemo::default();
    for name in ["foo", "bar", "foo"] {
        assert_eq!(target(&ctx, &memo, Language::Java, "Main.java", name, EdgeKind::Calls, 2, 0).as_deref(), Some(name));
    }
    assert_eq!(ctx.reads("Main.java"), 1);
}

// Fork 4fdda779 name-matcher.ts:4542-4544, 14625: an unreadable line does not establish a bare call.
#[test]
fn exact_name_memo_caches_unreadable_files_until_cleared() {
    let mut ctx = CountingContext::default();
    ctx.memory.add_node(node("property", NodeKind::Property, "it", "Spec::it", "other.js", Language::Javascript, 1));
    let memo = ExactNameMemo::default();
    for _ in 0..2 {
        assert_eq!(target(&ctx, &memo, Language::Javascript, "missing.js", "it", EdgeKind::Calls, 1, 0).as_deref(), Some("property"));
    }
    assert_eq!(ctx.reads("missing.js"), 1);
    memo.clear();
    assert_eq!(target(&ctx, &memo, Language::Javascript, "missing.js", "it", EdgeKind::Calls, 1, 0).as_deref(), Some("property"));
    assert_eq!(ctx.reads("missing.js"), 2);
}

// Fork 4fdda779 name-matcher.ts:4539-4564, 14621-14625: the same bare-call result follows a cache clear.
#[test]
fn exact_name_memo_clear_rereads_bare_call_source() {
    let ctx = js_context();
    let memo = ExactNameMemo::default();
    assert_eq!(target(&ctx, &memo, Language::Javascript, "main.js", "it", EdgeKind::Calls, 1, 0).as_deref(), Some("it-function"));
    assert_eq!(ctx.reads("main.js"), 1);
    memo.clear();
    assert_eq!(target(&ctx, &memo, Language::Javascript, "main.js", "it", EdgeKind::Calls, 1, 0).as_deref(), Some("it-function"));
    assert_eq!(ctx.reads("main.js"), 2);
}

mod integration {
    use super::*;

    /// Fork name-matcher.ts:4911-4940: two imported bare calls share one module index; clearing rebuilds it.
    #[test]
    fn zit_python_module_index_once_until_memo_clear() {
        let mut ctx = CountingContext::default();
        ctx.memory.add_file("main.py", "from external.one import red\nfrom external.two import blue\nred()\nblue()\n");
        for name in ["red", "blue"] {
            ctx.memory.add_node(node(name, NodeKind::Function, name, name, "other.py", Language::Python, 1));
        }
        let memo = ExactNameMemo::default();
        for (name, line) in [("red", 3), ("blue", 4)] {
            assert_eq!(target(&ctx, &memo, Language::Python, "main.py", name, EdgeKind::Calls, line, 0), None);
        }
        assert_eq!(ctx.scans.get(), 1);
        memo.clear();
        assert_eq!(target(&ctx, &memo, Language::Python, "main.py", "red", EdgeKind::Calls, 3, 0), None);
        assert_eq!(ctx.scans.get(), 2);
    }
}
