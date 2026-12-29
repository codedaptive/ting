// codechi:test zit
use std::sync::Arc;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{Language, NodeKind};

use crate::project::test_project::{file_record, node, TestProject};
use super::behind;
use crate::folder::sparse_top_of;
use ::shared::git::default_vcs;

#[test]
fn behind_uses_project_source_for_containment_and_staleness() {
    for (contents, expected) in [
        ("fn a() {}\n", false),
        ("fn a() { changed(); }\n", true),
    ] {
        let symbol = node("a", NodeKind::Function, "a.rs", Language::Rust);
        let mut record = file_record("a.rs", Language::Rust, 1);
        record.content_hash = "509a0a5b5ce4e59f5039e30a39324342d7a161296bb8eba761983faaeebf6efd".into();
        let project = TestProject::with_rows("behind-source", &[symbol.clone()], &[], &[record], false);
        assert!(!project.root().join("a.rs").exists());
        let mut fixture = FileSourceFixture::contract();
        fixture.files.push(("a.rs".into(), contents.as_bytes().to_vec()));
        let files = MemoryFileSource::from_fixture(project.root(), &fixture, None, false);
        let opened = project.open().with_file_source(Arc::new(files));
        let top = sparse_top_of(&default_vcs(), project.root());
        assert_eq!(behind(&opened, &top, &[symbol], None), expected, "source bytes: {contents:?}");
    }
}

#[test]
fn absent_left_out_path_is_not_behind_and_absent_held_path_is() {
    let records: Vec<_> = ["outside/b.rs", "inside/gone.rs"].into_iter().map(|path| file_record(path, Language::Rust, 1)).collect();
    let symbols: Vec<_> = records.iter().map(|record| node(&record.path, NodeKind::Function, &record.path, Language::Rust)).collect();
    let fixture = TestProject::with_rows("behind-left-out", &symbols, &[], &records, false);
    fixture.sparse_checkout(&[("inside/a.rs", "fn a() {}\n"), ("outside/b.rs", "fn b() {}\n")], "inside");
    assert!(!fixture.root().join("outside/b.rs").exists());
    let project = fixture.open();
    let top = sparse_top_of(&default_vcs(), fixture.root());
    for (symbol, expected) in symbols.into_iter().zip([false, true]) {
        assert_eq!(behind(&project, &top, std::slice::from_ref(&symbol), None), expected, "{}", symbol.file_path);
    }
}
