use serde_json::{json, Value};

use crate::blast_repo::BlastRepo;
use crate::indexed_repo::IndexedRepo;
use ::tool_nav_calls::callers::handle_callers::handle_callers;
use ::tool_nav_impact::impact::handle_impact::handle_impact;
use ::cli_registry::tool_registry::orphans::handle_orphans;

const SOURCE: &str = r#"
pub fn target() {}
pub fn first() { target(); }
pub fn second() { target(); }
pub fn top() { first(); }
pub fn lonely() {}
pub struct Widget;
impl Widget { pub fn action(&self) {} }
pub trait Speak { fn speak(&self); }
impl Speak for Widget { fn speak(&self) {} }
"#;

const NAME_TARGET: &str = "export function crossTarget() { return 1; }\nexport function localCaller() { crossTarget(); }\n";
const NAME_CALLER: &str = "export function crossCaller() { crossTarget(); }\n";

const UNRESOLVED: &str = r#"
pub enum Strategy { Literal(LiteralStrategy), Prefix(PrefixStrategy), Suffix(SuffixStrategy) }
use self::Strategy::*;
pub struct LiteralStrategy;
impl LiteralStrategy { pub fn is_match(&self, x: &str) -> bool { x.is_empty() } }
pub struct PrefixStrategy;
impl PrefixStrategy { pub fn is_match(&self, x: &str) -> bool { x.len() > 1 } }
pub struct SuffixStrategy;
impl SuffixStrategy { pub fn is_match(&self, x: &str) -> bool { x.len() > 2 } }
pub fn matches(strategy: &Strategy, x: &str) -> bool {
    match *strategy {
        Literal(ref s) => { s.never_defined(x); s.is_match(x) },
        Prefix(ref s) => s.is_match(x),
        Suffix(ref s) => s.is_match(x),
    }
}
"#;

mod navigation;
use navigation::*;

mod orphans;
use orphans::*;

mod extraction;
use extraction::*;

pub(super) const FALLBACK_PATH: &str = "Sources/App/Editor.swift";
pub(super) const FALLBACK_SOURCE: &str = "extension StatusEditor {\n    final class EditorStore {\n        typealias EditorClient = AutocompleteService.Client\n          & PostingService.Client\n        var client: (any EditorClient)?\n        func post() -> Bool { validate() }\n        func validate() -> Bool { true }\n    }\n}\nfunc run<T>(body: () throws -> sending T) -> T { fatalError() }\n";

pub(super) fn assert_fallback_record(store: &::store_handle::Store) {
    let file = store.file_by_path(FALLBACK_PATH).unwrap().unwrap();
    let errors = file.errors.as_deref().unwrap_or_default();
    assert!(errors.iter().any(|error| error.code.as_deref() == Some("fallback_only")), "{file:?}");
    assert!(errors.iter().all(|error| error.severity != ::shared_model::Severity::Error
        && !matches!(error.code.as_deref(), Some("parse_error" | "parser_error"))), "{file:?}");
}

mod errors;
use errors::*;

pub(crate) fn cases(cases: &mut crate::Cases) {
    // Start the six Git histories first so the other workers can cover the shorter checks.
    scenarios!(cases;
        orphans_completeness,
    );
    rows!(cases, fallback_read;
        zit_fallback_read_callers: ("callers", false, "May be missing edges: 1 file not in the index"),
        zit_fallback_read_impact: ("impact", false, "May be missing edges: 1 file not in the index"),
        zit_fallback_read_callers_with_parse_failure: ("callers", true, "May be missing edges: 2 files not in the index"),
        zit_fallback_read_impact_with_parse_failure: ("impact", true, "May be missing edges: 2 files not in the index"),
    );
    rows!(cases, no_extractor;
        zit_no_extractor_callers: ("callers", false, false, "Complete."),
        zit_no_extractor_impact: ("impact", false, false, "Complete."),
        zit_no_extractor_orphans: ("orphans", false, false, "Complete."),
        zit_no_extractor_and_parse_failure: ("callers", true, false, "May be missing edges: 1 file not in the index"),
        zit_no_extractor_source: ("callers", false, true, "May be missing edges: 1 file not in the index"),
    );
    rows!(cases, needs_reindex;
        zit_needs_reindex_callers: ("callers"),
        zit_needs_reindex_impact: ("impact"),
        zit_needs_reindex_orphans: ("orphans"),
    );
    scenarios!(cases;
        callers_completeness,
        impact_completeness,
        missing_json_completeness,
        tool_completeness_parse_failure,
        zit_node_bearing_uncoded_error_is_not_missing,
        tool_completeness_zero_node_parse_error_warning_is_not_indexed,
    );
}
