#[path = "cases/is_canonical_indexed_path.rs"]
mod is_canonical_indexed_path;
#[path = "cases/normalize_grep_prefix.rs"]
mod normalize_grep_prefix;
#[path = "cases/search_index_text.rs"]
mod search_index_text;
#[path = "cases/search_stage.rs"]
mod search_stage;

fn indexed(label: &str, paths: &[&str]) -> project_fake::FakeProject {
    let files: Vec<_> = paths.iter().map(|path| {
        graph_reader::contracts::rows::file(path, shared_model::Language::Typescript)
    }).collect();
    let rows = graph_data::StoreBatch { files: &files, ..Default::default() };
    project_fake::FakeProject::with_rows(format!("/{label}"), &rows).unwrap()
}
