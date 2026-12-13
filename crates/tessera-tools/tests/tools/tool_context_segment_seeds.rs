//! `IndexedProject::context_segment_seeds` over a real index written through the store's writer: the cap of 8 is
//! taken over verified live names only, in order.

use ::shared::test_support::TempDir;
use ::shared::Node;
use ::shared::NodeKind;
use ::store::location::database_path;
use ::store::Store;
use ::store::StoreBatch;
use ::tool_support::project::open_indexed_project;
use ::tool_support::project::with_indexed_project;

use crate::search_index::sym;

fn function(name: &str, file: &str) -> Node {
    sym(name, NodeKind::Function, name, name, file)
}

/// A project root in a temp folder whose index holds `nodes`.
fn project(label: &str, nodes: &[Node]) -> TempDir {
    let dir = TempDir::new(&format!("project-{label}"));
    let writer = Store::open_writer(&database_path(&dir.path)).unwrap();
    let batch = StoreBatch {
        nodes,
        edges: &[],
        references: &[],
        files: &[],
    };
    writer.write_batch(&batch).unwrap();
    writer.close().unwrap();
    dir
}

/// The seeds the project at `dir` answers for `query`, opened as the server opens it.
fn seeds(dir: &TempDir, query: &str) -> Vec<String> {
    let handle = open_indexed_project(&dir.path).unwrap();
    with_indexed_project(&*handle, |p| p.context_segment_seeds(query))
        .unwrap()
        .unwrap()
}

fn rit_segment_vocab_cap_stale_names_do_not_consume_live_slots() {
    // Fork index.ts:2763-2772,3294: verify each seed before counting it.
    let mut nodes: Vec<Node> = ["ParseConfigA", "ParseConfigB", "ParseConfigC", "ParseConfigD", "ParseConfigE", "ParseConfigF", "ParseConfigG", "ParseConfigH", "ParseConfigI"]
        .iter().map(|name| function(name, "src/stale.rs")).collect();
    nodes.extend(["ParseConfigLiveA", "ParseConfigLiveB", "ParseConfigLiveC", "ParseConfigLiveD", "ParseConfigLiveE", "ParseConfigLiveF", "ParseConfigLiveG", "ParseConfigLiveH"]
        .iter().map(|name| function(name, "src/live.rs")));
    let dir = project("seeds-stale-before-limit", &nodes);
    let writer = Store::open_writer(&database_path(&dir.path)).unwrap();
    assert_eq!(writer.delete_file_rows("src/stale.rs").unwrap(), 9);
    writer.close().unwrap();
    assert_eq!(seeds(&dir, "parse config"), vec!["ParseConfigLiveA", "ParseConfigLiveB", "ParseConfigLiveC", "ParseConfigLiveD", "ParseConfigLiveE", "ParseConfigLiveF", "ParseConfigLiveG", "ParseConfigLiveH"]);
}

fn rit_segment_vocab_cap_nine_live_names_are_ordered_and_capped_at_eight() {
    // Fork index.ts:2763-2772,3294.
    let nodes: Vec<Node> = ["ParseConfigI", "ParseConfigH", "ParseConfigG", "ParseConfigF", "ParseConfigE", "ParseConfigD", "ParseConfigC", "ParseConfigB", "ParseConfigA"]
        .iter().map(|name| function(name, "src/a.rs")).collect();
    let dir = project("seeds-live-limit", &nodes);
    assert_eq!(seeds(&dir, "parse config"), vec!["ParseConfigA", "ParseConfigB", "ParseConfigC", "ParseConfigD", "ParseConfigE", "ParseConfigF", "ParseConfigG", "ParseConfigH"]);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_segment_vocab_cap_stale_names_do_not_consume_live_slots,
        rit_segment_vocab_cap_nine_live_names_are_ordered_and_capped_at_eight,
    );
}
