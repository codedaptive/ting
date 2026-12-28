// codechi:test zit
use std::sync::Arc;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::tool_support::handlers::OneStateAnswer;
use ::tool_support::project::test_project::{file_record, TestProject};
use ::tool_support::project::IndexedProject;

use super::file_view_parts::file_view_parts;

#[test]
fn file_view_parts_numbers_the_project_file_source() {
    for (text, expected) in [("fn memory() {\n    return;\n}", "1\tfn memory() {\n2\t    return;\n3\t}")] {
        let mut record = file_record("src/memory.rs", Language::Rust, 0);
        record.content_hash = "ffa070b4149d3fcb82a050c737da8e02a0d33e33dc92b4c7651823cd2397340d".into();
        let fixture = TestProject::with_rows("file-view-memory", &[], &[], &[record], false);
        let files = FileSourceFixture {
            files: vec![("src/memory.rs".into(), text.as_bytes().to_vec())],
            links: vec![], dirs: vec![], others: vec![], unnamed: vec![], unnamed_links: vec![],
        };
        let source = MemoryFileSource::from_fixture(fixture.root(), &files, Some(1_000), false);
        let project = fixture.open().with_file_source(Arc::new(source));
        match file_view_parts(&project, "src/memory.rs", None, None, false) {
            OneStateAnswer::Answer { tail, .. } => assert!(tail.contains(expected), "{tail}"),
            _ => panic!("expected file view"),
        }
    }
}

#[test]
fn file_view_parts_treats_a_flat_sparse_left_out_record_as_outside() {
    let record = file_record("outside/b.rs", Language::Rust, 0);
    let fixture = TestProject::with_rows("file-view-sparse", &[], &[], &[record], false);
    fixture.sparse_checkout(
        &[("inside/a.rs", "fn a() {}\n"), ("outside/b.rs", "fn old() {}\n")],
        "inside",
    );
    assert!(!fixture.root().join("outside/b.rs").exists());
    let mut source = FileSourceFixture::contract();
    source.files.extend([
        ("outside/b.rs".into(), b"fn memory() {}\n".to_vec()),
        ("inside/a.rs".into(), b"fn a() {}\n".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    assert_outside_view(&fixture.open().with_file_source(Arc::new(files)));
}

#[test]
fn file_view_parts_treats_a_flat_sparse_left_out_record_as_outside_below_repo_top() {
    let repo = TestProject::new("file-view-top", &[], false);
    let root = repo.root().join("sub");
    let index = TestProject::new("file-view-sub", &[("outside/b.rs", Language::Rust, 0)], false);
    std::fs::rename(index.root(), &root).unwrap();
    repo.sparse_checkout(
        &[("sub/inside/a.rs", "fn a() {}\n"), ("sub/outside/b.rs", "fn old() {}\n")],
        "sub/inside",
    );
    assert!(!root.join("outside/b.rs").exists());
    assert_outside_view(&IndexedProject::open(&root).unwrap());
}

fn assert_outside_view(project: &IndexedProject) {
    match file_view_parts(project, "outside/b.rs", None, None, false) {
        OneStateAnswer::Answer { body, tail, completeness: None, used } => {
            assert!(body.is_empty(), "{body}");
            assert_eq!(tail, ::tool_support::folder::outside_folder_text("outside/b.rs"));
            assert!(used.is_empty());
        }
        _ => panic!("expected an absent file view"),
    }
}
