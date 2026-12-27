// codechi:test zit
use super::read_inline_check::read_inline_check;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{Language, NodeKind};
use ::tool_support::handlers::OneStateAnswer;
use ::tool_support::project::test_project::{file_record, node, TestProject};
use serde_json::Value;
use std::sync::Arc;

#[test]
fn read_inline_check_reads_memory_bytes() {
    for (file, source, hash) in [("a.rs", "fn a() {}\n", "509a0a5b5ce4e59f5039e30a39324342d7a161296bb8eba761983faaeebf6efd")] {
        let target = node("a", NodeKind::Function, file, Language::Rust);
        let fixture_project = TestProject::with_rows("inline-memory", &[target.clone()], &[], &[file_record(file, Language::Rust, 1)], false);
        let mut fixture = FileSourceFixture::contract();
        fixture.files = vec![(file.into(), source.as_bytes().to_vec())];
        let files = MemoryFileSource::from_fixture(fixture_project.root(), &fixture, None, false);
        let project = fixture_project.open().with_file_source(Arc::new(files));
        let OneStateAnswer::Answer { body, .. } = read_inline_check(&project, &target) else { panic!("expected answer for {file}") };
        let answer: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(answer["hash"], hash, "{file}: {answer}");
        assert_eq!(answer["stale"], true, "{file}: {answer}");
    }
}
