//! The store-backed run against the in-memory one: the same small Swift and TypeScript projects, extracted by the
//! kernel, give the same edges through `resolve_store_references` over a real temp-folder store
//! (`support::store_index`) as through a `ReferenceResolver` over a `MemoryContext` (`support::e2e::Graph`), at
//! batch sizes 1, 3 and 10,000.

use std::collections::HashSet;

use ::shared_model::Edge;

use crate::support::e2e::Graph;
use crate::support::store_index::store_index;

/// Edges as comparable rows, deduplicated as the store's unique constraint does (source, target, kind, line,
/// column; the first one wins), sorted.
fn rows(edges: &[Edge]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out: Vec<String> = edges
        .iter()
        .filter(|e| seen.insert((e.source.clone(), e.target.clone(), e.kind, e.line, e.column)))
        .map(|e| {
            let meta = e
                .metadata
                .as_ref()
                .map(|m| serde_json::Value::Object(m.clone()).to_string());
            format!(
                "{} {} -> {} @{:?}:{:?} {:?} {:?}",
                e.kind.as_str(),
                e.source,
                e.target,
                e.line,
                e.column,
                meta,
                e.provenance
            )
        })
        .collect();
    out.sort();
    out
}

fn resolved(rows: &[String]) -> usize {
    rows.iter().filter(|r| r.contains("resolvedBy")).count()
}

fn same_edges(files: &[(&str, &str)], with_imports: bool) {
    let memory = if with_imports {
        Graph::index_with_imports(files)
    } else {
        Graph::index(files)
    };
    let expected = rows(memory.all_edges());
    assert!(resolved(&expected) > 0, "the fixture resolves something");
    for batch_size in [1, 3, 10_000] {
        let stored = store_index(files, with_imports, batch_size);
        assert_eq!(rows(&stored.edges), expected, "batch size {batch_size}");
        let stats = &stored.outcome.stats;
        assert_eq!(
            stats.unresolved,
            memory.failed().len(),
            "batch size {batch_size}"
        );
        assert_eq!(
            stored.outcome.parked,
            memory.failed().len(),
            "batch size {batch_size}"
        );
        // Resolved rows are deleted and failures parked: nothing is left pending.
        assert_eq!(
            stored.outcome.deleted, stats.resolved,
            "batch size {batch_size}"
        );
        assert_eq!(
            stored.outcome.counts.pending_references, 0,
            "batch size {batch_size}"
        );
        assert_eq!(
            stored.outcome.counts.edges,
            expected.len(),
            "batch size {batch_size}"
        );
    }
}

/// Use sites stored before the declarations they reach; a static call a protocol extension supplies (read through
/// the stored `extends`/conformance edges), an extension's member, a nested type and an external type.
const SWIFT: [(&str, &str); 6] = [
    ("Sources/App/Use.swift", "func useMake() { _ = TestHelpers.make() }\nfunc useExtra() { TestHelpers.extra() }\nfunc usePdefault() { Conf.pdefault() }\n"),
    ("Sources/App/TestHelpers.swift", "enum TestHelpers { static func make() -> Int { 1 } }\n"),
    ("Sources/App/TestHelpers+Extra.swift", "extension TestHelpers { static func extra() {} }\n"),
    ("Sources/App/Decode.swift", "import Foundation\nfunc decode() { _ = JSONDecoder.make() }\n"),
    ("Sources/App/Proto.swift", "protocol Proto {}\nextension Proto { static func pdefault() {} }\nenum Conf: Proto, Missing {}\n"),
    ("Sources/App/Nested.swift", "enum Outer {\n    enum Inner { static func f() {} }\n    static func g() { Inner.f() }\n}\n"),
];

/// An importer stored first, the module it imports beside a namesake an import must beat, and a subclass of an
/// imported class.
const TYPESCRIPT: [(&str, &str); 4] = [
    ("src/main.ts", "import { helper, Base } from './util';\n\nexport class Child extends Base {}\n\nexport function run() {\n  return helper();\n}\n"),
    ("src/util.ts", "export function helper() {\n  return 1;\n}\n\nexport class Base {}\n"),
    ("src/other.ts", "export function helper() {\n  return 2;\n}\n"),
    ("src/lone.ts", "export function lone() {\n  return missing();\n}\n"),
];

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_swift_edges_match_the_memory_context", || {
        same_edges(&SWIFT, false);
    }),
    ("rit_typescript_edges_match_the_memory_context_with_imports", || {
        same_edges(&TYPESCRIPT, true);
    }),
    // By name alone `helper` is a tie between `util.ts` and `other.ts`, and a tie keeps the first node in index order.
    // The store's order is the fork's (`file_path`, `start_line`, `id`); a `MemoryContext` keeps the order nodes were
    // added in. Fed in path order, the two orders agree.
    ("rit_typescript_edges_match_the_memory_context_by_name", || {
        let mut by_path = TYPESCRIPT;
        by_path.sort_by_key(|(path, _)| *path);
        same_edges(&by_path, false);
    }),
    ("rit_a_tie_by_name_takes_the_first_node_in_the_stores_order", || {
        let stored = store_index(&TYPESCRIPT, false, 10);
        let calls: Vec<&Edge> = stored
            .edges
            .iter()
            .filter(|e| e.kind == ::shared_model::EdgeKind::Calls)
            .collect();
        let helper = calls
            .iter()
            .find(|e| e.metadata.as_ref().and_then(|m| m.get("refName")?.as_str()) == Some("helper"));
        let target = helper
            .map(|e| e.target.clone())
            .expect("the helper call resolved");
        let other = stored
            .edges
            .iter()
            .find(|e| e.target == target && e.source == "file:src/other.ts");
        assert!(
            other.is_some(),
            "the call lands on src/other.ts, first by path: {calls:?}"
        );
    }),
];
