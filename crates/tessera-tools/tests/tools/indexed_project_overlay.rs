//! Tool answers over a read-only overlay and its base search sidecar.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use shared::test_support::TempDir;
use shared_model::{Edge, EdgeKind, FileRecord, Node, NodeKind};
use store_location::database_path;
use graph_api::FileWrites;
use store_overlay::LayeredStore;
use store_handle::Store;
use graph_data::StoreBatch;
use tool_support_project::IndexedProject;

use crate::project::{edge, file, node};

struct Fixture {
    _dir: TempDir,
    base: PathBuf,
    overlay: PathBuf,
    synced: PathBuf,
}

fn batch<'a>(nodes: &'a [Node], edges: &'a [Edge], files: &'a [FileRecord]) -> StoreBatch<'a> {
    StoreBatch {
        nodes,
        edges,
        files,
        references: &[],
    }
}

fn index(root: &Path, nodes: &[Node], edges: &[Edge], files: &[FileRecord]) {
    let db = database_path(root);
    let store = Store::open_writer(&db).unwrap();
    store.write_batch(&batch(nodes, edges, files)).unwrap();
    store.close().unwrap();
    search_writer::SearchWriter::open(&db)
        .unwrap()
        .rebuild(nodes)
        .unwrap();
}

mod fixture;
use fixture::*;

fn args(value: Value) -> serde_json::Map<String, Value> {
    value.as_object().unwrap().clone()
}

mod opening;
use opening::*;

mod merged;
use merged::*;

mod stack;
use stack::*;

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        zit_overlay_open_refusals,
        zit_overlay_answers_callers_and_explore_through_the_opener,
        zit_overlay_tools_answer_merged_rows,
        zit_overlay_stack_answers_merged_rows_of_every_layer,
        zit_overlay_search_equals_one_synced_index,
        zit_overlay_stale_layer_search_fails_in_plain_words,
    );
}
