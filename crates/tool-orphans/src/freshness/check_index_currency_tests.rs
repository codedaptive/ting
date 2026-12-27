// codechi:test zit
use super::check_index_currency;
use ::server_core::projects::ProjectHandle;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::tool_support::project::test_project::{file_record, TestProject};
use ::tool_support::queries_shared::{ChangeStatus, ChangedFile};

#[test]
fn check_index_currency_uses_memory_file_bytes() {
    for (stored, expected) in [
        ("different", vec!["a.rs"]),
        ("509a0a5b5ce4e59f5039e30a39324342d7a161296bb8eba761983faaeebf6efd", vec![]),
    ] {
        let record = ::shared::FileRecord { content_hash: stored.into(), ..file_record("a.rs", Language::Rust, 0) };
        let fixture_project = TestProject::with_rows("currency-memory", &[], &[], &[record], false);
        let mut fixture = FileSourceFixture::contract();
        fixture.files = vec![("a.rs".into(), b"fn a() {}\n".to_vec())];
        let files = MemoryFileSource::from_fixture(fixture_project.root(), &fixture, None, false);
        let project = fixture_project.open();
        let changed = ChangedFile { path: "a.rs".into(), status: ChangeStatus::Modified, old_path: None, ranges: vec![], hunks: vec![], ranges_unread: false };
        assert_eq!(check_index_currency(project.graph().store(), &files, project.root(), &[changed]).unwrap(), expected, "{stored}");
    }
}
