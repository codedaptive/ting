// codechi:test rit

use std::cell::Cell;
use std::path::Path;
use std::process::Command;

use serde_json::{json, Value};
use ::store::{IndexCompletion, StateRead, Store, StoreBatch};
use ::store::location::database_path;
use ::store::schema::INDEXED_AT_COMMIT_KEY;
use ::tool_nav::handlers::callers::handle_callers::handle_callers;
use ::tool_nav::handlers::callees::handle_callees::handle_callees;
use ::tool_nav::handlers::impact::handle_impact::handle_impact;
use ::tool_orphans::handlers::orphans::handle_orphans;
use ::tool_support::handlers::{answer_in_one_state, OneStateAnswer};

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

macro_rules! cases {
    ($runner:ident; $($name:ident: $arg:expr),+ $(,)?) => {
        $(#[test] fn $name() { $runner($arg); })+
    };
}

fn nav_footer(which: &str) {
    let repo = indexed(which);
    let project = repo.project();
    let writes = writer(repo.root()).write_count().unwrap();
    let args = json!({"symbol":"target"});
    let result = match which {
        "callers" => handle_callers(&project, args.as_object().unwrap(), None),
        "impact" => handle_impact(&project, args.as_object().unwrap(), None),
        _ => unreachable!(),
    };
    assert!(!result.is_error, "{:?}", result.content);
    assert!(result.content[0].text.ends_with(&format!("\n\nComplete.\nIndex: {REVISION} write {writes}")), "{}", result.content[0].text);
}
cases!(nav_footer;
    zit_index_state_callers_footer: "callers",
    zit_index_state_impact_footer: "impact",
);

fn orphan_footer(format: &str) {
    let repo = BlastRepo::new("index-state-orphans");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned() {}\n");
    repo.commit("add");
    repo.index();
    let head = Command::new("git").current_dir(&repo.root).args(["rev-parse", "HEAD"]).output().unwrap();
    assert!(head.status.success());
    let revision = String::from_utf8(head.stdout).unwrap().trim().to_owned();
    let writes = finish(&writer(&repo.root), &revision);
    let project = repo.project();
    let args = json!({"base":"base", "format":format});
    let result = handle_orphans(&project, args.as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    if format == "text" {
        assert!(text.ends_with(&format!("Complete.\nIndex: {revision} write {writes}\n")), "{text}");
    } else {
        let value: Value = serde_json::from_str(text).unwrap();
        assert_eq!(value["indexState"], json!([{"folder":repo.root.to_string_lossy(),"revision":revision,"writes":writes}]));
        assert!(text.find("\"completeness\"").unwrap() < text.find("\"indexState\"").unwrap());
        let state = &text[text.find("\"indexState\"").unwrap()..];
        assert!(state.find("\"folder\"").unwrap() < state.find("\"revision\"").unwrap());
        assert!(state.find("\"revision\"").unwrap() < state.find("\"writes\"").unwrap());
    }
}
cases!(orphan_footer;
    zit_index_state_orphans_text: "text",
    zit_index_state_orphans_json: "json",
);

#[test]
fn zit_index_state_orphans_json_layers_top_first() {
    let base = indexed("layer-base");
    let repo = BlastRepo::new("layer-orphans");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", SOURCE);
    repo.commit("add");
    let head = Command::new("git").current_dir(&repo.root).args(["rev-parse", "HEAD"]).output().unwrap();
    assert!(head.status.success());
    let revision = String::from_utf8(head.stdout).unwrap().trim().to_owned();
    let base_writes = writer(base.root()).write_count().unwrap();
    let layer = ::store::LayeredStore::create(
        &database_path(&repo.root),
        Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
    ).unwrap();
    layer.begin_index_job(AT).unwrap();
    let (_, writes) = layer.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, &revision)], AT).unwrap();
    drop(layer);
    let project = ::tool_support::project::IndexedProject::open_overlay(&repo.root, &[base.root().to_path_buf()]).unwrap();
    let nav_args = json!({"symbol":"target"});
    let nav = handle_callers(&project, nav_args.as_object().unwrap(), None);
    assert!(!nav.is_error, "{:?}", nav.content);
    assert!(nav.content[0].text.ends_with(&format!("\nIndex: {revision} write {writes}\nIndex: {REVISION} write {base_writes}")), "{}", nav.content[0].text);
    let args = json!({"base":"base", "format":"json"});
    let result = handle_orphans(&project, args.as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    let value: Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert_eq!(value["indexState"], json!([
        {"folder":repo.root.to_string_lossy(),"revision":revision,"writes":writes},
        {"folder":base.root().to_string_lossy(),"revision":REVISION,"writes":base_writes}
    ]));
}

#[test]
fn zit_index_state_count_and_completion_settle_together() {
    use ::store::IndexCompletion::{Complete, Incomplete};
    use ::tool_support::completeness::read_one_state_counted;
    use ::tool_support::project::test_project::TestProject;

    for (case, expected) in [
        ("unfinished", (Incomplete, 2, 1)),
        ("append", (Incomplete, 5, 2)),
        ("finish", (Complete, 0, 2)),
        ("complete", (Complete, 0, 1)),
        ("store", (Incomplete, 2, 1)),
    ] {
        let repo = TestProject::new(case, &[("src/lib.rs", ::shared::Language::Rust, 1)], false);
        if case != "complete" {
            repo.leave_unfinished(2);
        }
        let mut calls = 0;
        let (outcome, waiting) = if case == "store" {
            let store = Store::open_reader(&database_path(repo.root())).unwrap();
            read_one_state_counted(&store, |_| {
                calls += 1;
                Ok(())
            })
        } else {
            repo.open().read_state_counted(|_| {
                calls += 1;
                match (case, calls) {
                    ("append", 1) => repo.leave_unfinished(3),
                    ("finish", 1) => {
                        writer(repo.root()).finish_index_job(&StoreBatch::default(), &[], AT)?;
                    }
                    _ => {}
                }
                Ok(())
            })
        }.unwrap();
        let StateRead::Read { states, .. } = outcome else { panic!("{case} did not settle") };
        assert_eq!(states.len(), 1, "{case}");
        assert_eq!((states[0].completion, waiting, calls), expected, "{case}");
    }
}

#[test]
fn zit_index_state_read_retries_after_a_write() {
    let repo = indexed("read-retry");
    let project = repo.project();
    let writer = writer(repo.root());
    let initial = writer.write_count().unwrap();
    let calls = Cell::new(0);
    let StateRead::Read { value, states } = project.read_state(|p| {
        calls.set(calls.get() + 1);
        let seen = p.graph().store().node_by_id("new-node")?.map(|node| node.id);
        if calls.get() == 1 {
            let nodes = [crate::project::node("new-node", ::shared::NodeKind::Function, "new_node", "new.rs", 1)];
            let files = [crate::project::file("new.rs")];
            writer.begin_index_job(AT)?;
            writer.finish_index_job(&StoreBatch { nodes: &nodes, files: &files, ..StoreBatch::default() }, &[], AT)?;
        }
        Ok(seen)
    }).unwrap() else { panic!("one write must settle"); };
    assert_eq!(calls.get(), 2);
    assert_eq!(value.as_deref(), Some("new-node"));
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].writes, initial + 1);
    assert_eq!(states[0].recorded_revision.as_deref(), Some(REVISION));
    assert_eq!(states[0].completion, IndexCompletion::Complete);
    let StateRead::Read { value, states } = project.read_state(|p| p.graph().store().node_by_id("new-node")).unwrap() else { panic!("next read must settle"); };
    assert_eq!(value.map(|node| node.id).as_deref(), Some("new-node"));
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].writes, initial + 1);
}

#[test]
fn zit_index_state_unsettled_has_no_rows() {
    let repo = indexed("unsettled");
    let project = repo.project();
    let writer = writer(repo.root());
    let initial = writer.write_count().unwrap();
    let calls = Cell::new(0);
    let result = answer_in_one_state(&project, |_| {
        calls.set(calls.get() + 1);
        finish(&writer, REVISION);
        OneStateAnswer::Answer { body: "a row that must not appear".into(), tail: String::new(), completeness: None, used: vec![] }
    });
    assert!(!result.is_error);
    assert_eq!(calls.get(), 3);
    assert_eq!(result.content[0].text, format!("May be missing edges: cut short by the index changing during all 3 reads\nIndex: {REVISION} write {}", initial + 3));
}

#[test]
fn zit_index_state_unsettled_incomplete_names_both() {
    let repo = indexed("unsettled-incomplete");
    let project = repo.project();
    let writer = writer(repo.root());
    let initial = writer.write_count().unwrap();
    writer.begin_index_job(AT).unwrap();
    let calls = Cell::new(0);
    let result = answer_in_one_state(&project, |_| {
        calls.set(calls.get() + 1);
        finish(&writer, REVISION);
        writer.begin_index_job(AT).unwrap();
        OneStateAnswer::Answer { body: "a row that must not appear".into(), tail: String::new(), completeness: None, used: vec![] }
    });
    assert!(!result.is_error);
    assert_eq!(calls.get(), 3);
    assert_eq!(result.content[0].text, format!("May be missing edges: cut short by the index changing during all 3 reads; the index's last build or sync did not finish in {}, and a sync is finishing it\nIndex: {REVISION} write {}", repo.root().display(), initial + 3));
}

#[test]
fn zit_index_state_incomplete_build() {
    let repo = indexed("incomplete");
    let writer = writer(repo.root());
    let writes = writer.write_count().unwrap();
    writer.begin_index_job(AT).unwrap();
    let project = repo.project();
    let args = json!({"symbol":"target"});
    let result = handle_callers(&project, args.as_object().unwrap(), None);
    assert!(!result.is_error);
    assert!(result.content[0].text.ends_with(&format!("May be missing edges: the index's last build or sync did not finish in {}, and a sync is finishing it\nIndex: {REVISION} write {writes}", repo.root().display())), "{}", result.content[0].text);
}

fn stale_file((which, format): (&str, &str)) {
    let repo = indexed(which);
    let path = repo.root().join("src/lib.rs");
    let original = std::fs::metadata(&path).unwrap();
    let changed = SOURCE.replace("target();", "targex();");
    assert_eq!(SOURCE.len(), changed.len());
    std::fs::write(&path, changed).unwrap();
    let file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.set_times(std::fs::FileTimes::new().set_modified(original.modified().unwrap())).unwrap();
    let project = repo.project();
    let writes = writer(repo.root()).write_count().unwrap();
    let args = json!({"symbol":"target", "format":format});
    let result = match which {
        "callers" => handle_callers(&project, args.as_object().unwrap(), None),
        "impact" => handle_impact(&project, args.as_object().unwrap(), None),
        "callees" => handle_callees(&project, args.as_object().unwrap(), None),
        _ => unreachable!(),
    };
    assert!(!result.is_error);
    let text = &result.content[0].text;
    if format == "json" {
        let value: Value = serde_json::from_str(text).unwrap();
        assert_eq!(value["indexState"], json!([{"folder":repo.root().to_string_lossy(),"revision":REVISION,"writes":writes}]));
        assert_eq!(value["staleFiles"], json!(["src/lib.rs"]));
        assert!(value["completeness"]["reasons"].as_array().unwrap().contains(&json!({"kind":"stale", "detail":"1 file differs on disk from the index: src/lib.rs"})));
        assert!(!text.contains("✗"), "{text}");
    } else {
        let detail = if which == "callees" { "\n" } else { "May be missing edges: 1 file differs on disk from the index: src/lib.rs\n" };
        assert!(text.ends_with(&format!("{detail}Stale: src/lib.rs\nIndex: {REVISION} write {writes}")), "{text}");
    }
}
cases!(stale_file;
    zit_index_state_stale_callers: ("callers", "text"),
    zit_index_state_stale_impact: ("impact", "text"),
    zit_index_state_stale_callees: ("callees", "text"),
    zit_index_state_stale_callers_json: ("callers", "json"),
    zit_index_state_stale_impact_json: ("impact", "json"),
);

fn missing_symbol((which, incomplete): (&str, bool)) {
    let repo = indexed(which);
    let store = writer(repo.root());
    let writes = store.write_count().unwrap();
    if incomplete {
        store.begin_index_job(AT).unwrap();
    }
    // A missing symbol uses no files, even when the indexed file has changed.
    std::fs::write(repo.root().join("src/lib.rs"), "changed on disk").unwrap();
    let project = repo.project();
    let args = json!({"symbol":"zzzqqq"});
    let result = match which {
        "callers" => handle_callers(&project, args.as_object().unwrap(), None),
        "impact" => handle_impact(&project, args.as_object().unwrap(), None),
        "callees" => handle_callees(&project, args.as_object().unwrap(), None),
        _ => unreachable!(),
    };
    let line = if incomplete {
        &format!("May be missing edges: the index's last build or sync did not finish in {}, and a sync is finishing it\n", repo.root().display())
    } else if which == "callees" { "" } else { "Complete.\n" };
    assert!(!result.is_error);
    assert_eq!(result.content[0].text, format!("No symbol \"zzzqqq\" found in the index\n\n{line}Index: {REVISION} write {writes}"));
}
cases!(missing_symbol;
    zit_index_state_missing_callers_complete: ("callers", false),
    zit_index_state_missing_callers_incomplete: ("callers", true),
    zit_index_state_missing_impact_complete: ("impact", false),
    zit_index_state_missing_impact_incomplete: ("impact", true),
    zit_index_state_missing_callees: ("callees", true),
);

/// Record the indexed file `path` as failed to parse (one `parse_error`) in an index job begun and finished at `at`
/// with `metadata`, and return the store's write count after it.
pub(super) fn mark_parse_failure(store: &Store, path: &str, at: i64, metadata: &[(&str, &str)]) -> u64 {
    let mut file = store.file_by_path(path).unwrap().unwrap();
    file.errors = Some(vec![::shared::ExtractionError {
        message: "extraction failed".into(), file_path: Some(path.into()),
        line: None, column: None, severity: ::shared::Severity::Error, code: Some("parse_error".into()),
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
cases!(missing_symbol_not_indexed;
    zit_index_state_missing_callers_not_indexed: "callers",
    zit_index_state_missing_impact_not_indexed: "impact",
);

#[test]
fn zit_index_state_stale_callers_all_files() {
    let repo = IndexedRepo::new("stale-many", &[
        ("src/a.ts", "export function crossTarget() { return 1; }\nexport function localCaller() { crossTarget(); }\n"),
        ("src/b.ts", "export function callerB() { crossTarget(); }\n"),
        ("src/c.ts", "export function callerC() { crossTarget(); }\n"),
        ("src/d.ts", "export function callerD() { crossTarget(); }\n"),
        ("src/e.ts", "export function callerE() { crossTarget(); }\n"),
        ("src/f.ts", "export function callerF() { crossTarget(); }\n"),
    ]);
    finish(&writer(repo.root()), REVISION);
    for path in ["src/a.ts", "src/b.ts", "src/c.ts", "src/d.ts", "src/e.ts", "src/f.ts"] {
        let path = repo.root().join(path);
        let original = std::fs::metadata(&path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let changed = text.replace("crossTarget", "crossTargex");
        assert_eq!(text.len(), changed.len());
        std::fs::write(&path, changed).unwrap();
        std::fs::OpenOptions::new().write(true).open(&path).unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(original.modified().unwrap())).unwrap();
    }
    let writes = writer(repo.root()).write_count().unwrap();
    let result = handle_callers(&repo.project(), json!({"symbol":"crossTarget"}).as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    for caller in ["callerB", "callerC", "callerD", "callerE", "callerF"] {
        assert!(text.contains(caller), "{text}");
    }
    let mut used = vec!["src/a.ts"];
    for line in text.lines().filter(|line| line.starts_with("- ")) {
        let path = line.rsplit_once(" - ").unwrap().1.rsplit_once(':').unwrap().0;
        if !used.contains(&path) { used.push(path); }
    }
    let mut sorted = used.clone();
    sorted.sort();
    assert_eq!(sorted, ["src/a.ts", "src/b.ts", "src/c.ts", "src/d.ts", "src/e.ts", "src/f.ts"]);
    assert!(text.contains(&format!("6 files differ on disk from the index: {}, +1 more", used[..5].join(", "))), "{text}");
    let stale = used.iter().map(|path| format!("Stale: {path}\n")).collect::<String>();
    assert!(text.ends_with(&format!("\n{stale}Index: {REVISION} write {writes}")), "{text}");
}

#[test]
fn zit_index_state_orphans_stale_files_json_report() {
    let repo = BlastRepo::new("stale-orphans-report");
    let caller = "export function crossCaller() { crossTarget(); }\n";
    repo.write("z.ts", caller);
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("a.ts", "export function crossTarget() { return 1; }\n");
    repo.commit("add target");
    repo.write("z.ts", "export function crossCaller() { crossTarget(); } // indexed\n");
    repo.index();
    repo.write("z.ts", caller);
    let result = handle_orphans(&repo.project(), json!({"base":"base", "format":"json"}).as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    let value: Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert_eq!(value["staleFiles"], json!(["z.ts"]));
    assert_eq!(value["guessed"][0]["name"], "crossTarget");
}

fn orphan_guidance(format: &str) {
    let repo = BlastRepo::new("stale-orphans");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned() {}\n");
    repo.commit("add");
    repo.index();
    let head = Command::new("git").current_dir(&repo.root).args(["rev-parse", "HEAD"]).output().unwrap();
    assert!(head.status.success());
    let revision = String::from_utf8(head.stdout).unwrap().trim().to_owned();
    let writes = finish(&writer(&repo.root), &revision);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn changed() {}\n");
    let args = if format == "refusal" { json!({}) } else { json!({"base":"base", "format":format}) };
    let result = handle_orphans(&repo.project(), args.as_object().unwrap(), None);
    let text = &result.content[0].text;
    if format == "refusal" {
        assert!(text.contains("base"), "{text}");
        assert!(!text.contains("Index:"), "{text}");
    } else if format == "json" {
        let parsed = serde_json::from_str::<Value>(text);
        assert!(parsed.is_ok(), "expected JSON object, got: {text}");
        let value = parsed.unwrap();
        assert!(value["message"].as_str().unwrap().starts_with("✗ the index has not caught up with 1 file: src/lib.rs. Let it sync"));
        assert_eq!(value["completeness"], json!({"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: src/lib.rs"},{"kind":"not-run","detail":"query not run: the index has not caught up with 1 file"}]}));
        assert_eq!(value["indexState"], json!([{"folder":repo.root.to_string_lossy(),"revision":revision,"writes":writes}]));
        assert_eq!(value["staleFiles"], json!(["src/lib.rs"]));
        let keys = ["\"message\"", "\"completeness\"", "\"indexState\"", "\"staleFiles\""];
        let positions: Vec<_> = keys.iter().map(|key| text.find(key).unwrap()).collect();
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{text}");
        assert!(text.starts_with("{\n  \"message\": "), "{text}");
        assert!(text.ends_with("}\n"), "{text}");
    } else {
        assert!(text.starts_with("✗ the index has not caught up with 1 file: src/lib.rs. Let it sync"), "{text}");
        assert!(text.ends_with(&format!("\n\nMay be missing edges: 1 file differs on disk from the index: src/lib.rs; query not run: the index has not caught up with 1 file\nStale: src/lib.rs\nIndex: {revision} write {writes}")), "{text}");
    }
}
cases!(orphan_guidance;
    zit_index_state_orphans_stale_text: "text",
    zit_index_state_orphans_stale_json_object: "json",
    zit_index_state_orphans_refusal: "refusal",
);
