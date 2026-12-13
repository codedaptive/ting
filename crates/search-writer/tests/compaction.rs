use search_writer::SearchWriter;
use shared::{test_support::TempDir, Language, Node, NodeKind};
use store::location::DATABASE_FILENAME;
/// A function node `id` named `name` in `file`, with qualified name `file::name` and no docstring or signature.
fn node(id: &str, name: &str, file: &str) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: format!("{file}::{name}"),
        file_path: file.into(),
        language: Language::Typescript,
        start_line: 1,
        end_line: 2,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn nodes(file: &str, count: usize) -> Vec<Node> {
    (0..count)
        .map(|i| node(&format!("{file}#{i}"), "word", file))
        .collect()
}

fn synced(writer: &mut SearchWriter, file: &str, count: usize) {
    writer.begin().unwrap();
    writer.replace_file(file, &nodes(file, count)).unwrap();
    writer.commit().unwrap();
}

#[test]
fn a_delta_past_two_percent_but_under_the_floor_needs_none() {
    let dir = TempDir::new("needs-compact-floor");
    let mut writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    writer.rebuild(&nodes("base.ts", 10)).unwrap();
    synced(&mut writer, "a.ts", 900);
    assert!(!writer.needs_compact().unwrap());
}

#[test]
fn a_delta_past_the_floor_and_two_percent_needs_one_until_compacted() {
    let dir = TempDir::new("needs-compact-due");
    let mut writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    let base = nodes("base.ts", 10);
    writer.rebuild(&base).unwrap();
    synced(&mut writer, "a.ts", 1_001);
    assert!(writer.needs_compact().unwrap());
    let mut all = base;
    all.extend(nodes("a.ts", 1_001));
    writer.compact(&all).unwrap();
    assert!(!writer.needs_compact().unwrap());
}

#[test]
fn retired_rows_count_toward_the_bound() {
    let dir = TempDir::new("needs-compact-retired");
    let mut writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    writer.rebuild(&nodes("a.ts", 1_001)).unwrap();
    assert!(!writer.needs_compact().unwrap());
    writer.begin().unwrap();
    writer.remove_file("a.ts").unwrap();
    writer.commit().unwrap();
    assert!(writer.needs_compact().unwrap());
}

#[test]
fn a_large_rebuild_reports_progress_before_publishing_the_base() {
    use search_sidecar::{base_path, search_sidecar_path};
    use search_writer::SearchSink;
    let dir = TempDir::new("rebuild-progress");
    let db = dir.join(DATABASE_FILENAME);
    let base = base_path(&search_sidecar_path(&db), 1);
    let mut w = SearchWriter::open(&db).unwrap();
    let mut during_build = 0;
    let mut after_publish = 0;
    let sink: &mut dyn SearchSink = &mut w;
    sink.rebuild_with_progress(&nodes("large.ts", 2501), &mut || {
        if base.exists() {
            after_publish += 1;
        } else {
            during_build += 1;
        }
    })
    .unwrap();
    assert!(during_build > 1 && after_publish > 1);
}
