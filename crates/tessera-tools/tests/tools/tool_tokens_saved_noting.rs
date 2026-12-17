//! Files noted by one-state answers over a real index.

use std::cell::{Cell, RefCell};

use ::tool_protocol::ToolResult;
use ::store_location::database_path;
use ::graph_data::status::INDEXED_AT_COMMIT_KEY;
use ::store_handle::Store;
use ::graph_data::StoreBatch;
use ::tool_support_answers::{answer_in_one_state, OneStateAnswer};
use ::tool_support_savings::answer_noting_in_one_state;

use crate::indexed_repo::IndexedRepo;

const REVISION: &str = "fixture-revision";
const AT: i64 = 1000;

fn finish(store: &Store) {
    store.begin_index_job(AT).unwrap();
    store.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, REVISION)], AT).unwrap();
}

fn indexed(label: &str) -> IndexedRepo {
    let repo = IndexedRepo::new(label, &[("src/a.ts", "export function a() {}\n")]);
    finish(&Store::open_writer(&database_path(repo.root())).unwrap());
    repo
}

fn answer(body: &str) -> OneStateAnswer {
    OneStateAnswer::Answer { body: body.into(), tail: String::new(), completeness: None, used: vec![] }
}

fn tokens_saved_noting_unsettled() {
    let repo = indexed("noting-unsettled");
    let project = repo.project();
    let writer = Store::open_writer(&database_path(repo.root())).unwrap();
    let initial = writer.write_count().unwrap();
    let calls = Cell::new(0);
    let files = RefCell::new(vec!["stale".into()]);
    let result = answer_noting_in_one_state(&project, false, false, &files, |_, noted| {
        assert!(noted.is_empty());
        noted.push("src/a.ts".into());
        calls.set(calls.get() + 1);
        finish(&writer);
        answer("src/a.ts:1")
    });
    assert!(!result.is_error);
    assert_eq!(calls.get(), 3);
    assert_eq!(result.content[0].text, format!("May be missing edges: cut short by the index changing during all 3 reads\nIndex: {REVISION} write {}", initial + 3));
    assert!(files.borrow().is_empty());
}

fn settled_text(body: &str, expected: &[&str]) {
    let repo = indexed("noting-text");
    let project = repo.project();
    let files = RefCell::new(vec!["stale".into()]);
    let plain = answer_in_one_state(&project, |_| answer(body));
    let result = answer_noting_in_one_state(&project, false, false, &files, |_, noted| {
        assert!(noted.is_empty());
        noted.extend(["src/a.ts".into(), "src/b.ts".into()]);
        answer(body)
    });
    assert!(!result.is_error);
    assert_eq!(result.content[0].text, plain.content[0].text);
    assert_eq!(&*files.borrow(), expected);
}

fn tokens_saved_noting_text_printed_file() {
    settled_text("src/a.ts:1\n", &["src/a.ts"]);
}

fn tokens_saved_noting_text_output_cap() {
    let body = format!("src/a.ts:1\n{}\nsrc/b.ts:1\n", "x".repeat(15_000));
    settled_text(&body, &["src/a.ts"]);
}

fn tokens_saved_noting_json() {
    let repo = indexed("noting-json");
    let files = RefCell::new(vec!["stale".into()]);
    let result = answer_noting_in_one_state(&repo.project(), false, true, &files, |_, noted| {
        assert!(noted.is_empty());
        noted.extend(["src/a.ts".into(), "src/b.ts".into()]);
        answer("{\"count\": 2}")
    });
    assert!(!result.is_error);
    let value: serde_json::Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert_eq!(value["count"], 2);
    assert_eq!(&*files.borrow(), &["src/a.ts", "src/b.ts"]);
}

fn tokens_saved_noting_failed() {
    let repo = indexed("noting-failed");
    let files = RefCell::new(vec!["stale".into()]);
    let result = answer_noting_in_one_state(&repo.project(), false, false, &files, |_, noted| {
        assert!(noted.is_empty());
        noted.push("src/a.ts".into());
        OneStateAnswer::Failed(ToolResult::text("read failed"))
    });
    assert_eq!(result.content[0].text, "read failed");
    assert!(files.borrow().is_empty());
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        tokens_saved_noting_unsettled,
        tokens_saved_noting_text_printed_file,
        tokens_saved_noting_text_output_cap,
        tokens_saved_noting_json,
        tokens_saved_noting_failed,
    );
}
