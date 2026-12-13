//! Swift calls on standard-library values reach no project method of the same name (fork
//! `swift-std-method-calls.test.ts`). Its four `it.todo` cases have no assertion.

use std::sync::OnceLock;

use crate::support::e2e::Graph;

const CALLERS: &str = "Sources/Kit/Callers.swift";
const DEFS: &str = "Sources/Kit/Defs.swift";

const DEFS_1: &str = "struct ProjectType {
    var n: Int = 0
}
private struct TopKHeap {
    var items: [Int] = []
    func sorted() -> [Int] { return items }
}
func useHeapLocal() -> [Int] {
    var heap = TopKHeap()
    return heap.sorted()
}
struct Bag {
    func map(_ f: (Int) -> Int) -> [Int] { return [] }
    func filter(_ f: (Int) -> Bool) -> [Int] { return [] }
    func contains(_ x: Int) -> Bool { return false }
}
";

const CALLERS_1: &str = "struct Holder {
    var items: [Int] = []
    func localTyped() -> [Int] { let arr: [Int] = [3, 1]; return arr.sorted() }
    func localInferred() -> [Int] { let arr = [3, 1]; return arr.sorted() }
    func param(_ arr: [Int]) -> [Int] { return arr.sorted() }
    func property() -> [Int] { return items.sorted() }
    func untypedLet(_ foo: Holder) -> [Int] { let x = foo.items; return x.sorted() }
    func mapChain(_ values: [Int]) -> [Int] { return values.map { $0 * 2 }.sorted() }
    func projectTypeNoSorted(_ p: ProjectType) -> [Int] { return p.sorted() }
    func arrayMap(_ xs: [Int]) -> [Int] { return xs.map { $0 } }
    func arrayFilter(_ xs: [Int]) -> [Int] { return xs.filter { $0 > 1 } }
    func arrayContains(_ xs: [Int]) -> Bool { return xs.contains(1) }
    func bagMap() -> [Int] { let bag = Bag(); return bag.map { $0 + 1 } }
}
";

fn only_project_members() -> &'static Graph {
    static G: OnceLock<Graph> = OnceLock::new();
    G.get_or_init(|| Graph::index(&[(DEFS, DEFS_1), (CALLERS, CALLERS_1)]))
}

const DEFS_2: &str = "func sorted(_ xs: [Int]) -> [Int] { return xs }
struct ProjectType {
    var n: Int = 0
}
extension ProjectType {
    func sorted() -> [Int] { return [] }
}
private struct TopKHeap {
    var items: [Int] = []
    func sorted() -> [Int] { return items }
}
";

const CALLERS_2: &str = "struct Holder {
    func genuineFree(_ x: [Int]) -> [Int] { return sorted(x) }
    func genuineProject(_ p: ProjectType) -> [Int] { return p.sorted() }
    func localTyped() -> [Int] { let arr: [Int] = [3, 1]; return arr.sorted() }
    func mapChain(_ values: [Int]) -> [Int] { return values.map { $0 }.sorted() }
}
";

fn with_free_and_project_sorted() -> &'static Graph {
    static G: OnceLock<Graph> = OnceLock::new();
    G.get_or_init(|| Graph::index(&[(DEFS, DEFS_2), (CALLERS, CALLERS_2)]))
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_std_value_s_sorted_is_never_a_project_types", || {
        let g = only_project_members();
        for caller in [
            "localTyped",
            "localInferred",
            "param",
            "property",
            "untypedLet",
            "mapChain",
            "projectTypeNoSorted",
        ] {
            let targets = g.call_targets(CALLERS, caller);
            assert!(
                !targets.contains(&"TopKHeap::sorted".to_string()),
                "{caller}: {targets:?}"
            );
        }
    }),
    ("rit_an_arrays_map_filter_and_contains_are_not_a_project_types", || {
        let g = only_project_members();
        for caller in ["arrayMap", "arrayFilter", "arrayContains"] {
            let targets = g.call_targets(CALLERS, caller);
            assert!(
                targets.iter().all(|t| !t.starts_with("Bag::")),
                "{caller}: {targets:?}"
            );
        }
    }),
    ("rit_a_project_typed_locals_std_named_call_still_reaches_its_member", || {
        let g = only_project_members();
        assert!(g
            .call_targets(DEFS, "useHeapLocal")
            .contains(&"TopKHeap::sorted".to_string()));
        assert!(g
            .call_targets(CALLERS, "bagMap")
            .contains(&"Bag::map".to_string()));
    }),
    ("rit_a_bare_sorted_still_reaches_the_free_function_and_a_std_values_reaches_none", || {
        let g = with_free_and_project_sorted();
        assert!(g
            .call_targets(CALLERS, "genuineFree")
            .contains(&"sorted".to_string()));
        for caller in ["localTyped", "mapChain"] {
            let targets = g.call_targets(CALLERS, caller);
            let project: Vec<&String> = targets
                .iter()
                .filter(|q| *q == "sorted" || q.ends_with("::sorted"))
                .collect();
            assert!(project.is_empty(), "{caller}: {project:?}");
        }
    }),
    ("rit_a_project_typed_parameters_sorted_still_reaches_its_member", || {
        let g = with_free_and_project_sorted();
        assert!(g
            .call_targets(CALLERS, "genuineProject")
            .contains(&"ProjectType::sorted".to_string()));
    }),
];
