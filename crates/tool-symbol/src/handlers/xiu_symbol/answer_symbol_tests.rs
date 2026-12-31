// codechi:test zit
use super::answer_symbol;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{Language, NodeKind};
use ::tool_support::project::test_project::{file_record, node, TestProject};
use serde_json::{json, Value};
use std::sync::Arc;

#[test]
fn answer_symbol_reads_memory_bytes() {
    for (name, file, source, hash) in [("a", "a.rs", "fn a() {}\n", "509a0a5b5ce4e59f5039e30a39324342d7a161296bb8eba761983faaeebf6efd")] {
        let fixture_project = TestProject::with_rows("symbol-memory", &[node(name, NodeKind::Function, file, Language::Rust)], &[], &[file_record(file, Language::Rust, 1)], false);
        let mut fixture = FileSourceFixture::contract();
        fixture.files = vec![(file.into(), source.as_bytes().to_vec())];
        let files = MemoryFileSource::from_fixture(fixture_project.root(), &fixture, None, false);
        let project = fixture_project.open().with_file_source(Arc::new(files));
        let args = json!({"symbol": name});
        let response = answer_symbol(&project, args.as_object().unwrap(), None);
        let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
        assert_eq!(answer["hash"], hash, "{name}: {answer}");
        assert_eq!(answer["stale"], true, "{name}: {answer}");
    }
}
