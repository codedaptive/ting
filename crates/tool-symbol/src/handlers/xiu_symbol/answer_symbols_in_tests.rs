// codechi:test zit
use super::answer_symbols_in;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::tool_support::project::test_project::TestProject;
use serde_json::{json, Value};
use std::sync::Arc;

#[test]
fn answer_symbols_in_reads_memory_bytes() {
    for (file, source, hash) in [("a.rs", "fn a() {}\n", "509a0a5b5ce4e59f5039e30a39324342d7a161296bb8eba761983faaeebf6efd")] {
        let fixture_project = TestProject::new("symbols-in-memory", &[(file, Language::Rust, 1)], false);
        let mut fixture = FileSourceFixture::contract();
        fixture.files = vec![(file.into(), source.as_bytes().to_vec())];
        let files = MemoryFileSource::from_fixture(fixture_project.root(), &fixture, None, false);
        let project = fixture_project.open().with_file_source(Arc::new(files));
        let args = json!({"file": file});
        let response = answer_symbols_in(&project, args.as_object().unwrap(), None);
        let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
        assert_eq!(answer["hash"], hash, "{file}: {answer}");
        assert_eq!(answer["stale"], true, "{file}: {answer}");
    }
}
