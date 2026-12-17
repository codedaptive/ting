use ccvcslib::Vcs;
use tool_orphans_io::OrphansIoOver;
use vcs_fake::Repository;
use vcs_steps::Step;

#[test]
fn both_project_adapters_meet_the_file_contract() {
    use graph_data::StoreBatch;
    use project_fake::FakeProject;
    use shared_model::{FileRecord, Language};
    use tool_orphans_io::{search_project, ProjectIo};
    let root = shared::test_support::TempDir::new("orphans-contract");
    let path = root.join("a.rs");
    std::fs::write(&path, "run\nrun\n").unwrap();
    let row = FileRecord {
        path: "a.rs".into(), content_hash: "hash".into(), language: Language::Rust, size: 8,
        modified_at: 1, indexed_at: 1, node_count: 0, errors: None, generated: Some(false),
    };
    let mut project = FakeProject::with_rows(&root.path, &StoreBatch { files: &[row], ..Default::default() }).unwrap();
    project.sources.insert(path, "run\nrun\n", 1);
    let search = |pattern: &str, cap| search_project(&project, pattern, cap);
    let io = ProjectIo { sources: &project.sources, root: &root.path, search: &search };
    tool_orphans_model::contracts::io(&io, false);
    let vcs = Repository::default();
    vcs.make_repository(&root.path).unwrap();
    vcs.apply(&root.path, Step::Write("old.rs", "before")).unwrap();
    vcs.stage_all(&root.path).unwrap();
    let merge_base = vcs.commit_index(&root.path, "a", "a@b", "base").unwrap();
    let diff = OrphansIoOver { sources: io.sources, root: io.root, search: &search, vcs: &vcs, merge_base };
    tool_orphans_model::contracts::io(&diff, true);
}
