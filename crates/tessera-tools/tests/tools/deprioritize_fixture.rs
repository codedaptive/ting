//! The repositories the `deprioritize_config` tests rank. The product and the helper hold the same function,
//! `usageMeter`, so the path is the only thing that tells them apart. The project config
//! (`PROJECT_CONFIG_FILENAME`) is written with an mtime the test sets, so a reload is seen without a sleep.

use std::time::{Duration, SystemTime};

use serde_json::json;
use ::shared::NodeKind;
use ::source_files_validation::PROJECT_CONFIG_FILENAME;
use ::tool_explore::explore::context::find_relevant_context;
use ::tool_explore::explore::context::FindRelevantContextOptions;
use ::tool_support::project::IndexedProject;

use super::indexed_repo::IndexedRepo;

/// The product file: `usageMeter` outside the `optional-skills/` helper tree.
pub const PRODUCT: &str = "apps/desktop/meter/meter.ts";
/// The peripheral helper: the same function under `optional-skills/`.
pub const HELPER: &str = "optional-skills/usage/scripts/usage_calc.ts";
/// A second helper in the same tree, for the negation case.
pub const OTHER_HELPER: &str = "optional-skills/usage/scripts/other_calc.ts";

const BODY: &str = "export function usageMeter(): number {\n  return 1;\n}\n";

/// The product and the helper, indexed, with no project config (`PROJECT_CONFIG_FILENAME`).
pub fn repo(label: &str) -> IndexedRepo {
    repo_with(label, &[])
}

/// As `repo`, with `extra` files (path, text) beside the product and the helper.
pub fn repo_with(label: &str, extra: &[(&str, &str)]) -> IndexedRepo {
    let mut files = vec![(PRODUCT, BODY), (HELPER, BODY)];
    files.extend_from_slice(extra);
    IndexedRepo::new(label, &files)
}

/// Write the project config (`PROJECT_CONFIG_FILENAME`) as `body` in the repository root, with its mtime set to
/// `secs` after the epoch.
pub fn write_config(repo: &IndexedRepo, body: &str, secs: u64) {
    let path = repo.root().join(PROJECT_CONFIG_FILENAME);
    std::fs::write(&path, body).unwrap();
    let file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
    let mtime = SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
    file.set_times(std::fs::FileTimes::new().set_modified(mtime))
        .unwrap();
}

/// Remove the project config (`PROJECT_CONFIG_FILENAME`) from the repository root.
pub fn remove_config(repo: &IndexedRepo) {
    std::fs::remove_file(repo.root().join(PROJECT_CONFIG_FILENAME)).unwrap();
}

/// The text `search` answers for `query`, over functions, with a ten-hit limit, through the server's table.
pub fn search_text_for(repo: &IndexedRepo, query: &str) -> String {
    repo.text(
        "search",
        json!({"query": query, "kind": "function", "limit": 10}),
    )
}

/// The text `search` answers for `usage`.
pub fn search_text(repo: &IndexedRepo) -> String {
    search_text_for(repo, "usage")
}

/// Whether `first` appears before `second` in `text`. Both must appear.
pub fn appears_before(text: &str, first: &str, second: &str) -> bool {
    let at = |path: &str| {
        text.find(path)
            .unwrap_or_else(|| panic!("{path} is missing from:\n{text}"))
    };
    at(first) < at(second)
}

/// The files of the context roots that explore's retrieval ranks for `query` over `project`, best first.
pub fn explore_roots_for(project: &IndexedProject, query: &str) -> Vec<String> {
    let options = FindRelevantContextOptions {
        search_limit: 8,
        traversal_depth: 3,
        max_nodes: 200,
        min_score: 0.2,
        node_kinds: Some(vec![NodeKind::Function]),
        ..Default::default()
    };
    let context = find_relevant_context(project, query, &options).unwrap();
    let nodes = context.subgraph.nodes();
    context
        .subgraph
        .roots
        .iter()
        .map(|root| {
            nodes
                .iter()
                .find(|node| &node.id == root)
                .unwrap()
                .file_path
                .clone()
        })
        .collect()
}

/// The files of the context roots that explore's retrieval ranks for `usage`, over a project opened for this call.
pub fn explore_root_files(repo: &IndexedRepo) -> Vec<String> {
    explore_roots_for(&repo.project(), "usage")
}
