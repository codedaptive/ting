//! tool-support's `store_over` over a real index: the blast walk's `BlastStore` queries answered from the rows
//! `index_repo` wrote for a small Rust repository, whose spans and calls are known from its source.

use blast_store_api::BlastStore;
use ::tool_support::queries_shared::store_over;

use crate::blast_repo::BlastRepo;

/// `core` spans L3-L5 of src/lib.rs; `caller_a` and `caller_b` call it from their own folders.
const LIB: &str = "pub mod app;\npub mod web;\npub fn core(x: u32) -> u32 {\n    x + 1\n}\n";
const APP: &str = "pub fn caller_a() -> u32 {\n    crate::core(1)\n}\n";
const WEB: &str = "pub fn caller_b() -> u32 {\n    crate::core(2)\n}\n";

fn indexed(label: &str) -> BlastRepo {
    let repo = BlastRepo::new(label);
    repo.write("src/lib.rs", LIB);
    repo.write("src/app/mod.rs", APP);
    repo.write("src/web/mod.rs", WEB);
    repo.commit("one");
    repo.index();
    repo
}

fn rit_file_nodes_are_found_by_project_relative_path_and_missing_files_are_none() {
    let repo = indexed("store-file");
    let project = repo.project();
    let store = store_over(project.graph().store());
    let file = store.file_node("src/lib.rs").unwrap().expect("src/lib.rs is indexed");
    assert_eq!((file.kind.as_str(), file.path.as_str()), ("file", "src/lib.rs"));
    assert_eq!(store.file_node("src/missing.rs").unwrap(), None);
}

fn rit_the_symbol_around_a_changed_line_is_its_seed() {
    let repo = indexed("store-overlap");
    let project = repo.project();
    let store = store_over(project.graph().store());
    let seeds = store.symbols_overlapping("src/lib.rs", 4, 4).unwrap();
    let named: Vec<(&str, &str, &str)> =
        seeds.iter().map(|n| (n.name.as_str(), n.kind.as_str(), n.span.as_str())).collect();
    assert_eq!(named, [("core", "function", "L3-L5")]);
}

fn rit_incoming_calls_come_from_both_callers_and_are_not_questionable() {
    let repo = indexed("store-incoming");
    let project = repo.project();
    let store = store_over(project.graph().store());
    let core = store.symbols_overlapping("src/lib.rs", 4, 4).unwrap().remove(0);
    let edges = store.incoming_edges(&[core.id.clone()], &["calls"]).unwrap();
    assert!(edges.iter().all(|e| e.target == core.id && e.kind == "calls" && !e.questionable), "{edges:?}");
    let sources: Vec<String> = edges.iter().map(|e| e.source.clone()).collect();
    let mut callers: Vec<(String, String)> =
        store.nodes_by_ids(&sources).unwrap().into_iter().map(|n| (n.name, n.path)).collect();
    callers.sort();
    assert_eq!(
        callers,
        [
            ("caller_a".to_string(), "src/app/mod.rs".to_string()),
            ("caller_b".to_string(), "src/web/mod.rs".to_string())
        ]
    );
}

fn rit_ids_with_no_node_are_left_out() {
    let repo = indexed("store-ids");
    let project = repo.project();
    let store = store_over(project.graph().store());
    let core = store.symbols_overlapping("src/lib.rs", 4, 4).unwrap().remove(0);
    let nodes = store.nodes_by_ids(&[core.id.clone(), "no-such-id".to_string()]).unwrap();
    assert_eq!(nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["core"]);
}

fn rit_source_paths_and_in_degree_count_the_callers() {
    let repo = indexed("store-signal");
    let project = repo.project();
    let store = store_over(project.graph().store());
    let core = store.symbols_overlapping("src/lib.rs", 4, 4).unwrap().remove(0);
    let paths = store.incoming_source_paths(&[core.id.clone()]).unwrap();
    let of_core = &paths[&core.id];
    assert!(of_core.contains("src/app/mod.rs") && of_core.contains("src/web/mod.rs"), "{of_core:?}");
    let degree = store.in_degree(&[core.id.clone()]).unwrap();
    assert!(degree[&core.id] >= 2, "two calls at least: {degree:?}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_file_nodes_are_found_by_project_relative_path_and_missing_files_are_none,
        rit_the_symbol_around_a_changed_line_is_its_seed,
        rit_incoming_calls_come_from_both_callers_and_are_not_questionable,
        rit_ids_with_no_node_are_left_out,
        rit_source_paths_and_in_degree_count_the_callers,
    );
}
