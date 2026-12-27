// codechi:test zit
use std::sync::Arc;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::tool_support::handlers::OneStateAnswer;
use ::tool_support::project::test_project::{file_record, TestProject};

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
