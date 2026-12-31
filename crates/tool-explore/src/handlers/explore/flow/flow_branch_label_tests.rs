// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::{edge, sym};
use super::*;
use ::shared::EdgeKind;
use ::shared::Language;
use ::store::Store;
use ::store::StoreBatch;
use ::tool_support::project::test_project::file_record;
use ::tool_support::project::test_project::TestProject;
#[test]
fn flow_branch_label_compares_project_file_source_size_and_mtime() {
    use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
    use std::sync::Arc;

    let text = "function alpha() {\n if (ready) {\n  run();\n }\n}";
    for (size_delta, modified_at, expected) in [
        (0, 1_000, "ready"),
        (1, 1_000, ""),
        (0, 1_001, ""),
    ] {
        let caller = sym("alpha", 1, 4);
        let mut record = file_record("a.ts", Language::Typescript, 1);
        record.size = u64::try_from(text.len()).unwrap() + size_delta;
        record.modified_at = 1_000;
        record.content_hash = ::source_files::hash_content(text);
        let fixture = TestProject::with_rows("branch-memory", &[caller.clone()], &[], &[record], false);
        let files = FileSourceFixture {
            files: vec![("a.ts".into(), text.as_bytes().to_vec())],
            links: vec![], dirs: vec![], others: vec![], unnamed: vec![], unnamed_links: vec![],
        };
        let source = MemoryFileSource::from_fixture(fixture.root(), &files, Some(modified_at), false);
        let project = fixture.open().with_file_source(Arc::new(source));
        let mut call = edge("alpha", "run", EdgeKind::Calls);
        call.line = Some(3);
        call.column = Some(2);
        assert_eq!(flow_branch_label(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), &caller, &call).unwrap(), expected);
    }
}

#[test]
fn rit_real_native_grammar_labels_only_unchanged_indexed_source_and_errors_do_not_become_unconditional()
{
    let caller = sym("alpha", 1, 4);
    let fixture = TestProject::with_rows("branch-adapter", &[caller.clone()], &[], &[], false);
    let text = "function alpha() {\n if (ready) {\n  run();\n }\n}";
    let path = fixture.root().join("a.ts");
    std::fs::write(&path, text).unwrap();
    let meta = std::fs::metadata(&path).unwrap();
    let stat = ::source_files::stat_of(&meta, meta.len());
    let mut record = file_record("a.ts", Language::Typescript, 1);
    record.size = stat.size;
    record.modified_at = stat.modified_at;
    record.content_hash = ::source_files::hash_content(text);
    let writer =
        Store::open_writer(&::store::location::database_path(fixture.root())).unwrap();
    writer
        .write_batch(&StoreBatch {
            nodes: &[],
            edges: &[],
            references: &[],
            files: &[record],
        })
        .unwrap();
    writer.close().unwrap();
    let project = fixture.open();
    let mut call = edge("alpha", "run", EdgeKind::Calls);
    call.line = Some(3);
    call.column = Some(2);
    assert_eq!(
        flow_branch_label(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), &caller, &call).unwrap(),
        "ready"
    );
    std::fs::write(&path, "changed").unwrap();
    assert_eq!(flow_branch_label(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), &caller, &call).unwrap(), "");
    std::fs::remove_file(&path).unwrap();
    assert_eq!(flow_branch_label(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), &caller, &call).unwrap(), "");
}
