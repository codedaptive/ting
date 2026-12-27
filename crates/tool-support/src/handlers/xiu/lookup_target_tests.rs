// codechi:test zit
use std::sync::Arc;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{Language, NodeKind};
use serde_json::json;

use crate::project::test_project::{file_record, node, TestProject};
use super::lookup_target;

#[test]
fn lookup_target_uses_project_source_for_containment() {
    for (present, expected) in [
        (true, Ok(("a".to_string(), "a.rs".to_string()))),
        (false, Err(json!({"candidates": [], "not_found": "No symbol named \"a\" in the index."}))),
    ] {
        let symbol = node("a", NodeKind::Function, "a.rs", Language::Rust);
        let record = file_record("a.rs", Language::Rust, 1);
        let project = TestProject::with_rows("lookup-source", &[symbol], &[], &[record], false);
        assert!(!project.root().join("a.rs").exists());
        let mut fixture = FileSourceFixture::contract();
        if present {
            fixture.files.push(("a.rs".into(), b"fn a() {}\n".to_vec()));
        }
        let files = MemoryFileSource::from_fixture(project.root(), &fixture, None, false);
        let opened = project.open().with_file_source(Arc::new(files));
        assert_eq!(
            lookup_target(&opened, "a", None).map(|node| (node.id, node.file_path)),
            expected,
            "file present in project source: {present}"
        );
    }
}
