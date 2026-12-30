// codechi:test rit
use serde_json::{json, Value};

use crate::blast_repo::BlastRepo;
use crate::indexed_repo::IndexedRepo;
use ::tool_nav::handlers::callers::handle_callers::handle_callers;
use ::tool_nav::handlers::impact::handle_impact::handle_impact;
use ::tool_orphans::handlers::orphans::handle_orphans;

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

macro_rules! type_use_callers_rows {
    ($($name:ident: $metadata:expr => $reason:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let repo = IndexedRepo::new("type-use-callers", &[
                ("target.ts", "export class Widget {}\n"),
                ("caller.ts", "export function runner() {}\n"),
            ]);
            crate::tool_edge_marks::write_type_use(repo.root(), "runner", "Widget", $metadata);
            let result = handle_callers(&repo.project(), json!({"symbol":"Widget", "format":"json"}).as_object().unwrap(), None);
            let answer: serde_json::Value = serde_json::from_str(&result.content[0].text).unwrap();
            let reasons = answer["completeness"]["reasons"].as_array().unwrap();
            assert_eq!(reasons.iter().filter(|reason| reason["kind"] == "name-only").count(), $reason, "{answer}");
            if $reason == 1 {
                assert_eq!(reasons.iter().find(|reason| reason["kind"] == "name-only").unwrap()["detail"], "1 edge bound by name only");
            }
        }
    )+};
}

type_use_callers_rows!(
    zit_type_use_callers_fuzzy: json!({"resolvedBy":"fuzzy", "confidence":0.5, "typeQualified":true}) => 1,
    zit_type_use_callers_plain: json!({"resolvedBy":"fuzzy", "confidence":0.5}) => 1,
);

#[test]
fn callers_completeness() {
    let repo = IndexedRepo::new("completeness-callers", &[("src/lib.rs", SOURCE), ("src/unresolved.rs", UNRESOLVED), ("a.ts", NAME_TARGET), ("z.ts", NAME_CALLER)]);
    let project = repo.project();
    assert_eq!(project.graph().store().failed_references_named(&["never_defined"]).unwrap().len(), 1);
    let mut failures = Vec::new();
    for (label, args, prefix, line) in [
        ("complete", json!({"symbol":"target"}), "", "Complete."),
        ("empty", json!({"symbol":"lonely"}), "No callers found in the index for \"lonely\"", "Complete."),
        ("inherent", json!({"symbol":"Widget::action"}), "", "Complete."),
        ("dynamic", json!({"symbol":"Widget::speak"}), "", "May be missing edges: dynamic dispatch can reach speak"),
        ("unresolved", json!({"symbol":"LiteralStrategy::is_match"}), "", "May be missing edges: 3 unresolved references named is_match"),
        ("missing unresolved", json!({"symbol":"never_defined"}), "No symbol \"never_defined\" found in the index", "May be missing edges: 1 unresolved reference named never_defined"),
        ("missing qualified unresolved", json!({"symbol":"LiteralStrategy::never_defined"}), "No symbol \"LiteralStrategy::never_defined\" found in the index", "May be missing edges: 1 unresolved reference named LiteralStrategy::never_defined"),
        ("limit", json!({"symbol":"target", "limit":1}), "", "May be missing edges: cut short by the limit of 1"),
        ("outside focus limit", json!({"symbol":"target", "limit":1, "__cgSessionFocus":["a.ts"]}), "", "May be missing edges: cut short by the limit of 1"),
        ("name-only", json!({"symbol":"crossTarget"}), "", "May be missing edges: 1 edge bound by name only"),
        ("name-only cut", json!({"symbol":"crossTarget", "limit":1}), "", "May be missing edges: cut short by the limit of 1"),
    ] {
        let result = handle_callers(&project, args.as_object().unwrap(), None);
        let text = &result.content[0].text;
        if label == "name-only cut" && (!text.contains("localCaller") || text.contains("crossCaller")) {
            failures.push(format!("{label}: expected only localCaller shown; got {text:?}"));
        }
        if label == "outside focus limit" && (!text.contains("## Outside focus (2)") || !text.contains("- … +1 more; pass limit: 2 to show all.") || text.contains("> Showing")) {
            failures.push(format!("{label}: expected only the outside list cut; got {text:?}"));
        }
        if result.is_error || !text.starts_with(prefix) || !text.ends_with(&format!("\n\n{line}\nIndex: no revision write 1")) {
            failures.push(format!("{label}: expected prefix {prefix:?}, completeness {line:?} and index state; got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn impact_completeness() {
    let repo = IndexedRepo::new("completeness-impact", &[("src/lib.rs", SOURCE), ("src/unresolved.rs", UNRESOLVED), ("a.ts", NAME_TARGET), ("z.ts", NAME_CALLER), ("outside/other.rs", "pub fn outside() {}\n")]);
    let project = repo.project();
    let mut failures = Vec::new();
    for (label, args, prefix, line) in [
        ("complete", json!({"symbol":"lonely"}), "", "Complete."),
        ("focus-empty", json!({"symbol":"outside", "__cgSessionFocus":["src"]}), "No impact found in the index for \"outside\"", "Complete."),
        ("name-only", json!({"symbol":"crossTarget"}), "", "May be missing edges: 1 edge bound by name only"),
        ("depth", json!({"symbol":"target", "depth":1}), "", "May be missing edges: cut short by depth 1"),
        ("inherent", json!({"symbol":"Widget::action"}), "", "Complete."),
        ("dynamic", json!({"symbol":"Widget::speak"}), "", "May be missing edges: dynamic dispatch can reach speak"),
        ("unresolved", json!({"symbol":"LiteralStrategy::is_match"}), "", "May be missing edges: 3 unresolved references named is_match"),
        ("missing unresolved", json!({"symbol":"never_defined"}), "No symbol \"never_defined\" found in the index", "May be missing edges: 1 unresolved reference named never_defined"),
        ("missing qualified unresolved", json!({"symbol":"LiteralStrategy::never_defined"}), "No symbol \"LiteralStrategy::never_defined\" found in the index", "May be missing edges: 1 unresolved reference named LiteralStrategy::never_defined"),
    ] {
        let result = handle_impact(&project, args.as_object().unwrap(), None);
        let text = &result.content[0].text;
        if result.is_error || !text.starts_with(prefix) || !text.ends_with(&format!("\n\n{line}\nIndex: no revision write 1")) {
            failures.push(format!("{label}: expected prefix {prefix:?}, completeness {line:?} and index state; got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn missing_json_completeness() {
    let repo = IndexedRepo::new("completeness-missing-json", &[("src/unresolved.rs", UNRESOLVED)]);
    let project = repo.project();
    let mut failures = Vec::new();
    for (tool, symbol) in [
        ("callers", "never_defined"),
        ("callers", "LiteralStrategy::never_defined"),
        ("impact", "never_defined"),
        ("impact", "LiteralStrategy::never_defined"),
    ] {
        let args = json!({"symbol": symbol, "format": "json"});
        let result = match tool {
            "callers" => handle_callers(&project, args.as_object().unwrap(), None),
            _ => handle_impact(&project, args.as_object().unwrap(), None),
        };
        let text = &result.content[0].text;
        let expected = json!({"complete": false, "reasons": [{
            "kind": "unresolved", "detail": format!("1 unresolved reference named {symbol}")
        }]});
        match serde_json::from_str::<Value>(text) {
            Ok(value) if value.get("completeness") == Some(&expected) => {}
            _ => failures.push(format!("{tool}/{symbol}: expected {expected}; got {text:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn orphans_completeness() {
    let mut failures = Vec::new();
    for (label, added, count, guessed, line, completeness) in [
        ("empty", "", 0, 0, "Complete.", json!({"complete":true,"reasons":[]})),
        ("complete", "pub fn orphaned_function() {}\n", 1, 0, "Complete.", json!({"complete":true,"reasons":[]})),
        ("inherent", "impl Widget { pub fn action(&self) {} }\n", 1, 0, "Complete.",
            json!({"complete":true,"reasons":[]})),
        ("dynamic", "impl Widget { fn speak(&self) {} }\n", 1, 0, "May be missing edges: dynamic dispatch can reach speak", json!({"complete":false,"reasons":[{"kind":"dynamic","detail":"dynamic dispatch can reach speak"}]})),
        ("name-only", "", 0, 1, "May be missing edges: 1 edge bound by name only", json!({"complete":false,"reasons":[{"kind":"name-only","detail":"1 edge bound by name only"}]})),
        ("unresolved", "", 0, 1, "May be missing edges: 3 unresolved references named is_match", json!({"complete":false,"reasons":[{"kind":"unresolved","detail":"3 unresolved references named is_match"}]})),
    ] {
        let repo = BlastRepo::new(&format!("completeness-orphans-{label}"));
        repo.write("src/lib.rs", "pub struct Widget;\n");
        let method = "impl LiteralStrategy { pub fn is_match(&self, x: &str) -> bool { x.is_empty() } }\n";
        if label == "name-only" { repo.write("z.ts", NAME_CALLER); }
        if label == "unresolved" { repo.write("src/unresolved.rs", &UNRESOLVED.replace(method, "")); }
        repo.commit("base");
        repo.git(&["tag", "base"]);
        repo.write("src/lib.rs", &format!("pub struct Widget;\n{added}"));
        if label == "name-only" { repo.write("a.ts", "export function crossTarget() { return 1; }\n"); }
        if label == "unresolved" { repo.write("src/extra.rs", method); }
        if !added.is_empty() || label == "name-only" || label == "unresolved" {
            repo.commit("add symbol");
        }
        repo.index();
        let project = repo.project();
        for format in ["text", "json"] {
            let args = json!({"base":"base", "format":format});
            let result = handle_orphans(&project, args.as_object().unwrap(), None);
            let text = &result.content[0].text;
            if result.is_error {
                failures.push(format!("{label}/{format}: tool error {text:?}"));
                continue;
            }
            if format == "text" {
                for expected in [format!("symbols with no callers found ({count})"), format!("symbols with no callers found unless the guess is right ({guessed})")] {
                    if !text.lines().any(|actual| actual == expected) {
                        failures.push(format!("{label}/text: missing {expected:?}; got {text:?}"));
                    }
                }
                if !text.ends_with(&format!("{line}\nIndex: no revision write 1\n")) {
                    failures.push(format!("{label}/text: expected completeness {line:?} and index state; got {text:?}"));
                }
            } else {
                match serde_json::from_str::<Value>(text) {
                    Ok(value) if value.get("completeness") == Some(&completeness) => {}
                    _ => failures.push(format!("{label}/json: expected {completeness}; got {text:?}")),
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn tool_completeness_parse_failure() {
    let repo = BlastRepo::new("completeness-parse-failure");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write("src/broken.rs", "}\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned_function() {}\n");
    repo.commit("add symbol");
    repo.index();
    let store = ::store::Store::open_writer(&::store::location::database_path(&repo.root)).unwrap();
    let mut file = store.file_by_path("src/broken.rs").unwrap().unwrap();
    file.errors = Some(vec![::shared::ExtractionError {
        message: "extraction failed".into(), file_path: Some("src/broken.rs".into()),
        line: None, column: None, severity: ::shared::Severity::Error, code: Some("parse_error".into()),
    }]);
    store.write_batch(&::store::StoreBatch { files: &[file], ..Default::default() }).unwrap();
    // The fixture starts a job it never finishes, so the answer also reads incomplete-index.
    store.begin_index_job(1_700_000_000_000).unwrap();
    let project = repo.project();
    let mut failures = Vec::new();
    for (label, result) in [
        ("callers", handle_callers(&project, json!({"symbol":"target"}).as_object().unwrap(), None)),
        ("impact", handle_impact(&project, json!({"symbol":"target"}).as_object().unwrap(), None)),
        ("orphans", handle_orphans(&project, json!({"base":"base"}).as_object().unwrap(), None)),
    ] {
        let text = &result.content[0].text;
        let line = format!("May be missing edges: 1 file not in the index; the index's last build or sync did not finish in {}, and a sync is finishing it", repo.root.display());
        if result.is_error || !text.trim_end().ends_with(&format!("{line}\nIndex: no revision write 1")) {
            failures.push(format!("{label}: expected {line:?} and index state; got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn needs_reindex(tool: &str) {
    let repo = BlastRepo::new("completeness-needs-reindex");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write("src/empty.rs", "// no symbols\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned_function() {}\n");
    repo.commit("add symbol");
    repo.index();
    let store = ::store::Store::open_writer(&::store::location::database_path(&repo.root)).unwrap();
    let mut file = store.file_by_path("src/empty.rs").unwrap().unwrap();
    file.node_count = 0;
    file.errors = None;
    store.write_batch(&::store::StoreBatch { files: &[file], ..Default::default() }).unwrap();
    let project = repo.project();
    let result = match tool {
        "callers" => handle_callers(&project, json!({"symbol":"target"}).as_object().unwrap(), None),
        "impact" => handle_impact(&project, json!({"symbol":"target"}).as_object().unwrap(), None),
        "orphans" => handle_orphans(&project, json!({"base":"base"}).as_object().unwrap(), None),
        _ => unreachable!(),
    };
    assert!(!result.is_error, "{:?}", result.content);
    assert!(result.content[0].text.trim_end().ends_with("May be missing edges: 1 file not in the index\nIndex: no revision write 1"), "{tool}: {}", result.content[0].text);
}

fn no_extractor(tool: &str, parse_failed: bool, source_unparsed: bool, line: &str) {
    let repo = BlastRepo::new(&format!("completeness-no-extractor-{tool}-{parse_failed}-{source_unparsed}"));
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write("notes/todo.txt", "Remember this.\n");
    if parse_failed { repo.write("src/broken.rs", "}\n"); }
    if source_unparsed { repo.write("src/legacy.abap", "REPORT legacy.\n"); }
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned_function() {}\n");
    repo.commit("add symbol");
    let db = ::store::location::database_path(&repo.root);
    let store = ::store::Store::open_writer(&db).unwrap();
    let mut search = ::search::search::corpus::SearchWriter::open(&db).unwrap();
    let options = ::index::IndexOptions {
        scan: Some(::source_files::ScanConfig {
            overrides: std::collections::HashMap::from([
                (".txt".to_string(), ::shared::Language::Unknown),
                (".abap".to_string(), ::shared::Language::Unknown),
            ]),
            ..Default::default()
        }),
        threads: 1,
        ..Default::default()
    };
    assert!(::index::index_repo(&repo.root, &store, &options, &mut search, &mut |_| {}, None).unwrap().success);
    let file = store.file_by_path("notes/todo.txt").unwrap().unwrap();
    assert_eq!(file.node_count, 0);
    assert!(file.errors.unwrap().iter().any(|error| error.code.as_deref() == Some("no_extractor")));
    if source_unparsed {
        let file = store.file_by_path("src/legacy.abap").unwrap().unwrap();
        assert_eq!(file.node_count, 0);
        assert!(file.errors.unwrap().iter().any(|error| error.code.as_deref() == Some("no_extractor")));
    }
    store.close().unwrap();
    let project = repo.project();
    let result = match tool {
        "callers" => handle_callers(&project, json!({"symbol":"target"}).as_object().unwrap(), None),
        "impact" => handle_impact(&project, json!({"symbol":"target"}).as_object().unwrap(), None),
        "orphans" => handle_orphans(&project, json!({"base":"base"}).as_object().unwrap(), None),
        _ => unreachable!(),
    };
    assert!(!result.is_error, "{:?}", result.content);
    assert!(result.content[0].text.trim_end().ends_with(&format!("{line}\nIndex: no revision write 1")), "{tool}: {}", result.content[0].text);
}

pub(super) const FALLBACK_PATH: &str = "Sources/App/Editor.swift";
pub(super) const FALLBACK_SOURCE: &str = "extension StatusEditor {\n    final class EditorStore {\n        typealias EditorClient = AutocompleteService.Client\n          & PostingService.Client\n        var client: (any EditorClient)?\n        func post() -> Bool { validate() }\n        func validate() -> Bool { true }\n    }\n}\nfunc run<T>(body: () throws -> sending T) -> T { fatalError() }\n";

pub(super) fn assert_fallback_record(store: &::store::Store) {
    let file = store.file_by_path(FALLBACK_PATH).unwrap().unwrap();
    let errors = file.errors.as_deref().unwrap_or_default();
    assert!(errors.iter().any(|error| error.code.as_deref() == Some("fallback_only")), "{file:?}");
    assert!(errors.iter().all(|error| error.severity != ::shared::Severity::Error
        && !matches!(error.code.as_deref(), Some("parse_error" | "parser_error"))), "{file:?}");
}

fn fallback_read(tool: &str, parse_failed: bool, line: &str) {
    let repo = BlastRepo::new(&format!("completeness-fallback-{tool}-{parse_failed}"));
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write(FALLBACK_PATH, FALLBACK_SOURCE);
    if parse_failed { repo.write("src/broken.rs", "}\n"); }
    repo.commit("base");
    repo.index();
    let project = repo.project();
    assert_fallback_record(project.graph().store());
    let result = match tool {
        "callers" => handle_callers(&project, json!({"symbol":"target"}).as_object().unwrap(), None),
        "impact" => handle_impact(&project, json!({"symbol":"target"}).as_object().unwrap(), None),
        _ => unreachable!(),
    };
    assert!(!result.is_error, "{:?}", result.content);
    assert!(result.content[0].text.trim_end().ends_with(&format!("{line}\nIndex: no revision write 1")), "{tool}: {}", result.content[0].text);
}

macro_rules! fallback_read_rows {
    ($($name:ident: ($tool:expr, $parse_failed:expr, $line:expr)),+ $(,)?) => {
        $(#[test] fn $name() { fallback_read($tool, $parse_failed, $line); })+
    };
}
fallback_read_rows!(
    zit_fallback_read_callers: ("callers", false, "May be missing edges: 1 file not in the index"),
    zit_fallback_read_impact: ("impact", false, "May be missing edges: 1 file not in the index"),
    zit_fallback_read_callers_with_parse_failure: ("callers", true, "May be missing edges: 2 files not in the index"),
    zit_fallback_read_impact_with_parse_failure: ("impact", true, "May be missing edges: 2 files not in the index"),
);

macro_rules! no_extractor_rows {
    ($($name:ident: ($tool:expr, $parse_failed:expr, $source_unparsed:expr, $line:expr)),+ $(,)?) => {
        $(#[test] fn $name() { no_extractor($tool, $parse_failed, $source_unparsed, $line); })+
    };
}
no_extractor_rows!(
    zit_no_extractor_callers: ("callers", false, false, "Complete."),
    zit_no_extractor_impact: ("impact", false, false, "Complete."),
    zit_no_extractor_orphans: ("orphans", false, false, "Complete."),
    zit_no_extractor_and_parse_failure: ("callers", true, false, "May be missing edges: 1 file not in the index"),
    zit_no_extractor_source: ("callers", false, true, "May be missing edges: 1 file not in the index"),
);

#[test]
fn zit_node_bearing_uncoded_error_is_not_missing() {
    let repo = IndexedRepo::new("completeness-uncoded", &[("src/lib.rs", "pub fn target() {}\n")]);
    let store = ::store::Store::open_writer(&::store::location::database_path(repo.root())).unwrap();
    let mut file = store.file_by_path("src/lib.rs").unwrap().unwrap();
    assert!(file.node_count > 0);
    file.errors = Some(vec![::shared::ExtractionError {
        message: "other error".into(), file_path: Some("src/lib.rs".into()),
        line: None, column: None, severity: ::shared::Severity::Error, code: None,
    }]);
    store.write_batch(&::store::StoreBatch { files: &[file], ..Default::default() }).unwrap();
    let result = handle_callers(&repo.project(), json!({"symbol":"target"}).as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    assert!(result.content[0].text.ends_with("\n\nComplete.\nIndex: no revision write 1"), "{}", result.content[0].text);
}

macro_rules! reindex_rows {
    ($($name:ident: $tool:expr),+ $(,)?) => { $(#[test] fn $name() { needs_reindex($tool); })+ };
}
reindex_rows!(
    zit_needs_reindex_callers: "callers",
    zit_needs_reindex_impact: "impact",
    zit_needs_reindex_orphans: "orphans",
);

#[test]
fn tool_completeness_zero_node_parse_error_warning_is_not_indexed() {
    let repo = BlastRepo::new("completeness-warning-only");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write("src/broken.rs", "}\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned_function() {}\n");
    repo.commit("add symbol");
    repo.index();
    // The fixture starts a job it never finishes, so the answer reads incomplete-index.
    ::store::Store::open_writer(&::store::location::database_path(&repo.root)).unwrap().begin_index_job(1_700_000_000_000).unwrap();
    let project = repo.project();
    let broken = project.graph().store().file_by_path("src/broken.rs").unwrap().unwrap();
    let errors = broken.errors.unwrap();
    assert!(!errors.is_empty() && errors.iter().all(|e| e.severity == ::shared::Severity::Warning), "{errors:?}");
    assert!(errors.iter().any(|e| e.code.as_deref() == Some("parse_error")), "{errors:?}");
    let mut failures = Vec::new();
    for (label, result) in [
        ("callers", handle_callers(&project, json!({"symbol":"target"}).as_object().unwrap(), None)),
        ("impact", handle_impact(&project, json!({"symbol":"target"}).as_object().unwrap(), None)),
        ("orphans", handle_orphans(&project, json!({"base":"base"}).as_object().unwrap(), None)),
    ] {
        let text = &result.content[0].text;
        if result.is_error || !text.trim_end().ends_with(&format!(
            "May be missing edges: 1 file not in the index; the index's last build or sync did not finish in {}, and a sync is finishing it\nIndex: no revision write 1",
            repo.root.display()
        )) {
            failures.push(format!("{label}: expected incomplete index and its state; got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
