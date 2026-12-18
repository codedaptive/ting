// codechi:test rit
//! `match_name`: Swift type-path and type calls first, then the name matcher, then the label retarget.

use super::ReferenceResolver;
use crate::test_support::node_at;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

const A: &str = "A.swift";
const SRC: &str = "enum API {
    struct Route {
        static func query() {}
    }
}
struct Other {
    func query() {}
}
struct Helpers {
    static func make(a: Int) {}
    static func make(b: Int) {}
}
func free() {}
";
const B: &str = "B.swift";
const CALLS: &str = "func caller() {
    API.Route.query()
    Helpers.make(b: 1)
    free()
    JSONDecoder.decode()
}
";

fn target(name: &str, line: u32) -> Option<String> {
    let ctx = swift_project(&[(A, SRC), (B, CALLS)]);
    let resolver = ReferenceResolver::new(&ctx);
    let mut r = uref(
        "caller",
        name,
        EdgeKind::Calls.into(),
        B,
        Language::Swift,
        line,
    );
    r.column = 4;
    resolver.match_name(&r).map(|f| f.target_node_id)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_type_path_call_lands_on_its_types_member_only() {
    let ctx = swift_project(&[(A, SRC)]);
    assert_eq!(target("API.Route.query", 2), Some(node_at(&ctx, A, 3).id));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_type_call_moves_to_the_overload_its_labels_fit() {
    let ctx = swift_project(&[(A, SRC)]);
    assert_eq!(target("Helpers.make", 3), Some(node_at(&ctx, A, 11).id));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn other_names_go_to_the_name_matcher() {
    let ctx = swift_project(&[(A, SRC)]);
    assert_eq!(target("free", 4), Some(node_at(&ctx, A, 13).id));
    assert_eq!(target("JSONDecoder.decode", 5), None);
}

mod integration {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use ::resolve_base::context::{MemoryContext, ResolutionContext};
    use ::resolve_base::test_support::node;
    use ::shared::{Node, NodeKind};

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

    /// Fork `name-matcher.ts:26365-26368`: the candidate-pick and settled-target visibility checks share the
    /// context's package-clause memo. Neither lexical reachability nor the bare-call checks read the candidate file,
    /// so both references and both visibility checks together read its clause once.
    #[test]
    fn zit_go_memo_shared_across_references_reads_clause_once() {
        let mut ctx = CountingContext::default();
        ctx.memory.add_file("a/use.go", "package a\nfunc first() { helper() }\nfunc second() { helper() }\n");
        ctx.memory.add_file("a/decl.go", "package a\nfunc helper() {}\n");
        ctx.memory.add_node(node("helper", NodeKind::Function, "helper", "a::helper", "a/decl.go", Language::Go, 2));
        let resolver = ReferenceResolver::new(&ctx);
        for (caller, line) in [("first", 2), ("second", 3)] {
            let mut r = uref(caller, "helper", EdgeKind::Calls.into(), "a/use.go", Language::Go, line);
            r.column = 15;
            assert_eq!(resolver.resolve_one(&r).map(|found| found.target_node_id).as_deref(), Some("helper"));
        }
        assert_eq!(ctx.reads.borrow().get("a/decl.go").copied().unwrap_or(0), 1);
    }
}
