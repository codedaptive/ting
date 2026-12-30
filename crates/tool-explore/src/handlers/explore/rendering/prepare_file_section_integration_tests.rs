// codechi:test zit
use std::sync::Arc;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::tool_support::project::test_project::{file_record, TestProject};

use super::super::flow::ExploreFlow;
use super::explore_render_fixture_tests::{budget, context, gather, group, sym};
use super::prepare_file_section;

#[test]
fn left_out_file_has_no_section_in_a_flat_sparse_folder() {
    let mut record = file_record("outside/b.rs", Language::Rust, 1);
    record.content_hash = ::source_files::hash_content("fn old() {}\n");
    let fixture = TestProject::with_rows("prepare-sparse-source", &[], &[], &[record], false);
    fixture.sparse_checkout(
        &[("inside/a.rs", "fn a() {}\n"), ("outside/b.rs", "fn old() {}\n")],
        "inside",
    );
    let mut source = FileSourceFixture::contract();
    source.files.push(("outside/b.rs".into(), b"fn a() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let project = fixture.open().with_file_source(Arc::new(files));
    let gather = gather();
    let flow = ExploreFlow::default();
    let mut group = group(vec![sym("old", 1, 1)]);
    group.path = "outside/b.rs".into();

    let result = prepare_file_section(
        &context(&project, &gather, &flow),
        &group,
        &budget(),
        &|_| false,
    );
    assert!(matches!(result, Ok(None)));
}
