use super::*;

pub(super) fn needs_reindex(tool: &str) {
    let repo = BlastRepo::new("completeness-needs-reindex");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write("src/empty.rs", "// no symbols\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned_function() {}\n");
    repo.commit("add symbol");
    repo.index();
    let store = ::store_handle::Store::open_writer(&::store_location::database_path(&repo.root)).unwrap();
    let mut file = store.file_by_path("src/empty.rs").unwrap().unwrap();
    file.node_count = 0;
    file.errors = None;
    store.write_batch(&::graph_data::StoreBatch { files: &[file], ..Default::default() }).unwrap();
    let project = repo.project();
    let result = match tool {
        "callers" => handle_callers(&project, json!({"symbol":"target"}).as_object().unwrap(), None),
        "impact" => handle_impact(&project, json!({"symbol":"target"}).as_object().unwrap(), None),
        "orphans" => handle_orphans(&project, json!({"base":"base"}).as_object().unwrap(), None),
        _ => unreachable!(),
    };
    assert!(!result.is_error, "{:?}", result.content);
    assert!(result.content[0].text.trim_end().ends_with("May be missing edges: 1 file not in the index\nIndex: no revision write 1"), "{tool}: {}", result.content[0].text);
}

pub(super) fn no_extractor(tool: &str, parse_failed: bool, source_unparsed: bool, line: &str) {
    let repo = BlastRepo::new(&format!("completeness-no-extractor-{tool}-{parse_failed}-{source_unparsed}"));
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write("notes/todo.txt", "Remember this.\n");
    if parse_failed { repo.write("src/broken.rs", "}\n"); }
    if source_unparsed { repo.write("src/legacy.abap", "REPORT legacy.\n"); }
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned_function() {}\n");
    repo.commit("add symbol");
    let db = ::store_location::database_path(&repo.root);
    let store = ::store_handle::Store::open_writer(&db).unwrap();
    let mut search = ::search_writer::SearchWriter::open(&db).unwrap();
    let options = ::index_types::IndexOptions {
        scan: Some(::shared_model::ScanConfig {
            overrides: std::collections::HashMap::from([
                (".txt".to_string(), ::shared_model::Language::Unknown),
                (".abap".to_string(), ::shared_model::Language::Unknown),
            ]),
            ..Default::default()
        }),
        threads: 1,
        ..Default::default()
    };
    assert!(::index_build::index_repo(&repo.root, &store, &options, &mut search, &mut |_| {}, None).unwrap().success);
    let file = store.file_by_path("notes/todo.txt").unwrap().unwrap();
    assert_eq!(file.node_count, 0);
    assert!(file.errors.unwrap().iter().any(|error| error.code.as_deref() == Some("no_extractor")));
    if source_unparsed {
        let file = store.file_by_path("src/legacy.abap").unwrap().unwrap();
        assert_eq!(file.node_count, 0);
        assert!(file.errors.unwrap().iter().any(|error| error.code.as_deref() == Some("no_extractor")));
    }
    store.close().unwrap();
    let project = repo.project();
    let result = match tool {
        "callers" => handle_callers(&project, json!({"symbol":"target"}).as_object().unwrap(), None),
        "impact" => handle_impact(&project, json!({"symbol":"target"}).as_object().unwrap(), None),
        "orphans" => handle_orphans(&project, json!({"base":"base"}).as_object().unwrap(), None),
        _ => unreachable!(),
    };
    assert!(!result.is_error, "{:?}", result.content);
    assert!(result.content[0].text.trim_end().ends_with(&format!("{line}\nIndex: no revision write 1")), "{tool}: {}", result.content[0].text);
}
