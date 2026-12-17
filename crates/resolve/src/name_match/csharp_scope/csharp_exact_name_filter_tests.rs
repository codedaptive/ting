// codechi:test rit
//! The C# and Razor branches of the fork's exact-name filter on their own (`name-matcher.ts:14565`, `14579`,
//! `14678-14680`).

use std::cell::RefCell;
use std::collections::HashMap;

use super::csharp_exact_name_filter::csharp_exact_name_filter;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn class(id: &str, qualified_name: &str, file: &str, language: Language, start: u32, end: u32) -> Node {
    let name = qualified_name.rsplit("::").next().unwrap();
    let mut n = node(id, NodeKind::Class, name, qualified_name, file, language, start);
    n.end_line = end;
    n
}

fn project() -> MemoryContext {
    let mut ctx = context_of(vec![class("current", "Current", "main.cs", Language::Csharp, 1, 3)]);
    ctx.add_file("main.cs", "class Current {\n  void Run() { Helper(); new Box<int>(); Box b; }\n}\n");
    ctx.add_file("box.cs", "namespace Far;\nclass Box {}\n");
    ctx
}

fn keeps(language: Language, kind: EdgeKind, name: &str, column: u32, candidate: &Node) -> Option<bool> {
    let ctx = project();
    let mut r = uref("caller", name, kind.into(), "main.cs", language, 2);
    r.column = column;
    let memo = ExactNameMemo::default();
    csharp_exact_name_filter(&r, &ctx, &memo).map(|admits| admits(candidate))
}

fn helper(owner: &str) -> Node {
    node("helper", NodeKind::Method, "Helper", &format!("{owner}::Helper"), "other.cs", Language::Csharp, 1)
}

#[test]
fn csharp_filter_applies_to_csharp_and_razor_only() {
    for language in [Language::Java, Language::Vbnet, Language::Kotlin] {
        assert_eq!(keeps(language, EdgeKind::Calls, "Helper", 15, &helper("Other")), None, "{language:?}");
    }
}

#[test]
fn csharp_bare_name_drops_an_unrelated_member_but_keeps_its_own() {
    assert_eq!(keeps(Language::Csharp, EdgeKind::Calls, "Helper", 15, &helper("Other")), Some(false));
    assert_eq!(keeps(Language::Csharp, EdgeKind::Calls, "Helper", 15, &helper("Current")), Some(true));
    // An instantiation is not `csharpBare` (14565).
    assert_eq!(keeps(Language::Csharp, EdgeKind::Instantiates, "Helper", 15, &helper("Other")), Some(true));
}

#[test]
fn csharp_type_from_another_file_needs_its_namespace() {
    let far = class("box", "Far::Box", "box.cs", Language::Csharp, 2, 2);
    assert_eq!(keeps(Language::Csharp, EdgeKind::References, "Box", 41, &far), Some(false));
    // Another language's type is not judged by namespace (14678).
    let kotlin = class("box", "Far::Box", "box.cs", Language::Kotlin, 2, 2);
    assert_eq!(keeps(Language::Csharp, EdgeKind::References, "Box", 41, &kotlin), Some(true));
}

#[test]
fn razor_name_is_judged_by_arity_only() {
    // `new Box<int>()` names a generic type (14680).
    let global = class("box", "Box", "box.cs", Language::Csharp, 2, 2);
    assert_eq!(keeps(Language::Razor, EdgeKind::Instantiates, "Box", 29, &global), Some(false));
    assert_eq!(keeps(Language::Razor, EdgeKind::Calls, "Helper", 15, &helper("Other")), Some(true));
    let far = class("far", "Far::Box", "box.cs", Language::Csharp, 2, 2);
    assert_eq!(keeps(Language::Razor, EdgeKind::References, "Box", 41, &far), Some(true));
}

/// ardalis/GuardClauses: both files open with a UTF-8 byte-order mark, which JavaScript's `\s` matches, so the fork's
/// `^\s*using` / `^\s*namespace` (8058, 8065) read the first line. `Guard.Against…` in the test file binds the class
/// `Ardalis.GuardClauses::Guard`, seen through `using Ardalis.GuardClauses;` (8148-8158); its constructor is a member
/// of `Guard`, not of a type around the reference, so the bare-name rule drops it (7940-7960).
#[test]
fn csharp_using_on_a_line_after_a_byte_order_mark_makes_the_type_visible() {
    let guard = class("guard", "Ardalis.GuardClauses::Guard", "src/Guard.cs", Language::Csharp, 3, 5);
    let ctor_name = "Ardalis.GuardClauses::Guard::Guard";
    let ctor = node("ctor", NodeKind::Method, "Guard", ctor_name, "src/Guard.cs", Language::Csharp, 4);
    let test = class("test", "GuardClauses.UnitTests::GuardTests", "test/GuardTests.cs", Language::Csharp, 7, 18);
    let mut ctx = context_of(vec![guard.clone(), ctor.clone(), test]);
    let declaration = "\u{feff}namespace Ardalis.GuardClauses;\n\npublic class Guard : IGuardClause\n{\n}\n";
    ctx.add_file("src/Guard.cs", declaration);
    ctx.add_file(
        "test/GuardTests.cs",
        "\u{feff}using Ardalis.GuardClauses;\nusing System;\nusing Xunit;\n\nnamespace GuardClauses.UnitTests\n{\n\
         \x20   public class GuardTests\n    {\n        public void Run(int input)\n        {\n\
         \x20           Guard.Against.NullOrOutOfRange(input, \"index\", 1, 3);\n        }\n    }\n}\n",
    );
    let mut r = uref("caller", "Guard", EdgeKind::References.into(), "test/GuardTests.cs", Language::Csharp, 11);
    r.column = 12;
    let memo = ExactNameMemo::default();
    let admits = csharp_exact_name_filter(&r, &ctx, &memo).unwrap();
    assert_eq!((admits(&guard), admits(&ctor)), (true, false));
}

/// A `MemoryContext` that counts `read_file` per path.
struct CountingContext {
    memory: MemoryContext,
    reads: RefCell<HashMap<String, usize>>,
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

/// Order Goal 4: over many references and candidates, one memo reads each file once.
#[test]
fn csharp_filter_reads_each_file_once_per_memo() {
    let ctx = CountingContext { memory: project(), reads: RefCell::default() };
    let memo = ExactNameMemo::default();
    let far = class("box", "Far::Box", "box.cs", Language::Csharp, 2, 2);
    for _ in 0..3 {
        for (kind, name, column) in [(EdgeKind::Calls, "Helper", 15), (EdgeKind::References, "Box", 29)] {
            let mut r = uref("caller", name, kind.into(), "main.cs", Language::Csharp, 2);
            r.column = column;
            let admits = csharp_exact_name_filter(&r, &ctx, &memo).unwrap();
            for candidate in [helper("Other"), helper("Current"), far.clone()] {
                admits(&candidate);
            }
        }
    }
    let reads = ctx.reads.borrow();
    assert_eq!((reads.get("main.cs"), reads.get("box.cs")), (Some(&1), Some(&1)));
}
