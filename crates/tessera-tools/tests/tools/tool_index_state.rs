//! Index-state footers and one-state reads over real indexes.

use std::cell::Cell;
use std::path::Path;
use std::process::Command;

use serde_json::{json, Value};
use graph_data::StateRead;
use ::graph_data::{IndexCompletion, StoreBatch};
use ::store_handle::Store;
use ::store_location::database_path;
use ::graph_data::status::INDEXED_AT_COMMIT_KEY;
use ::tool_nav_calls::callers::handle_callers::handle_callers;
use ::tool_nav_calls::callees::handle_callees::handle_callees;
use ::tool_nav_impact::impact::handle_impact::handle_impact;
use ::cli_registry::tool_registry::orphans::handle_orphans;
use ::tool_support_answers::{answer_in_one_state, OneStateAnswer};

use crate::blast_repo::BlastRepo;
use crate::indexed_repo::IndexedRepo;

const SOURCE: &str = "pub fn target() {}\npub fn caller() { target(); }\n";
const REVISION: &str = "fixture-revision";
const AT: i64 = 1000;

fn writer(root: &Path) -> Store {
    Store::open_writer(&database_path(root)).unwrap()
}

fn finish(store: &Store, revision: &str) -> u64 {
    store.begin_index_job(AT).unwrap();
    store.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, revision)], AT).unwrap().1
}

fn indexed(label: &str) -> IndexedRepo {
    let repo = IndexedRepo::new(label, &[("src/lib.rs", SOURCE)]);
    finish(&writer(repo.root()), REVISION);
    repo
}

mod footers;
use footers::*;

mod consistency;
use consistency::*;

mod missing;
use missing::*;

/// Record the indexed file `path` as failed to parse (one `parse_error`) in an index job begun and finished at `at`
/// with `metadata`, and return the store's write count after it.
pub(super) fn mark_parse_failure(store: &Store, path: &str, at: i64, metadata: &[(&str, &str)]) -> u64 {
    let mut file = store.file_by_path(path).unwrap().unwrap();
    file.errors = Some(vec![::shared_model::ExtractionError {
        message: "extraction failed".into(), file_path: Some(path.into()),
        line: None, column: None, severity: ::shared_model::Severity::Error, code: Some("parse_error".into()),
    }]);
    store.begin_index_job(at).unwrap();
    store.finish_index_job(&StoreBatch { files: &[file], ..StoreBatch::default() }, metadata, at).unwrap().1
}

fn missing_symbol_not_indexed(which: &str) {
    let repo = indexed(which);
    let writes = mark_parse_failure(&writer(repo.root()), "src/lib.rs", AT, &[]);
    let project = repo.project();
    let args = json!({"symbol":"zzzqqq"});
    let result = match which {
        "callers" => handle_callers(&project, args.as_object().unwrap(), None),
        "impact" => handle_impact(&project, args.as_object().unwrap(), None),
        _ => unreachable!(),
    };
    assert!(!result.is_error);
    assert_eq!(result.content[0].text, format!("No symbol \"zzzqqq\" found in the index\n\nMay be missing edges: 1 file not in the index\nIndex: {REVISION} write {writes}"));
}

mod stale;
use stale::*;

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, nav_footer;
        zit_index_state_callers_footer: ("callers"),
        zit_index_state_impact_footer: ("impact"),
    );
    rows!(cases, orphan_footer;
        zit_index_state_orphans_text: ("text"),
        zit_index_state_orphans_json: ("json"),
    );
    rows!(cases, stale_file;
        zit_index_state_stale_callers: (("callers", "text")),
        zit_index_state_stale_impact: (("impact", "text")),
        zit_index_state_stale_callees: (("callees", "text")),
        zit_index_state_stale_callers_json: (("callers", "json")),
        zit_index_state_stale_impact_json: (("impact", "json")),
    );
    rows!(cases, missing_symbol;
        zit_index_state_missing_callers_complete: (("callers", false)),
        zit_index_state_missing_callers_incomplete: (("callers", true)),
        zit_index_state_missing_impact_complete: (("impact", false)),
        zit_index_state_missing_impact_incomplete: (("impact", true)),
        zit_index_state_missing_callees: (("callees", true)),
    );
    rows!(cases, missing_symbol_not_indexed;
        zit_index_state_missing_callers_not_indexed: ("callers"),
        zit_index_state_missing_impact_not_indexed: ("impact"),
    );
    rows!(cases, orphan_guidance;
        zit_index_state_orphans_stale_text: ("text"),
        zit_index_state_orphans_stale_json_object: ("json"),
        zit_index_state_orphans_refusal: ("refusal"),
    );
    scenarios!(cases;
        zit_index_state_orphans_json_layers_top_first,
        zit_index_state_unsettled_has_no_rows,
        zit_index_state_unsettled_incomplete_names_both,
        zit_index_state_incomplete_build,
        zit_index_state_stale_callers_all_files,
        zit_index_state_orphans_stale_files_json_report,
    );
}
