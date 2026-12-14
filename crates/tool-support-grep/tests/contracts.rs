#[path = "cases/is_canonical_indexed_path.rs"]
mod is_canonical_indexed_path;
#[path = "cases/normalize_grep_prefix.rs"]
mod normalize_grep_prefix;
#[path = "cases/search_index_text.rs"]
mod search_index_text;
#[path = "cases/search_stage.rs"]
mod search_stage;

fn indexed(label: &str, paths: &[&str]) -> (shared::test_support::TempDir, project_fake::FakeProject) {
    let dir = shared::test_support::TempDir::new(label);
    let files: Vec<_> = paths.iter().map(|path| {
        graph_reader::contracts::rows::file(path, shared::Language::Typescript)
    }).collect();
    let rows = graph_api::StoreBatch { files: &files, ..Default::default() };
    let project = project_fake::FakeProject::with_rows(&dir.path, &rows).unwrap();
    (dir, project)
}
