use super::*;

pub(super) fn fallback_read(tool: &str, parse_failed: bool, line: &str) {
    let repo = BlastRepo::new(&format!("completeness-fallback-{tool}-{parse_failed}"));
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write(FALLBACK_PATH, FALLBACK_SOURCE);
    if parse_failed { repo.write("src/broken.rs", "}\n"); }
    repo.commit("base");
    repo.index();
    let project = repo.project();
    assert_fallback_record(project.graph().store());
    let result = match tool {
        "callers" => handle_callers(&project, json!({"symbol":"target"}).as_object().unwrap(), None),
        "impact" => handle_impact(&project, json!({"symbol":"target"}).as_object().unwrap(), None),
        _ => unreachable!(),
    };
    assert!(!result.is_error, "{:?}", result.content);
    assert!(result.content[0].text.trim_end().ends_with(&format!("{line}\nIndex: no revision write 1")), "{tool}: {}", result.content[0].text);
}

pub(super) fn zit_node_bearing_uncoded_error_is_not_missing() {
    let repo = IndexedRepo::new("completeness-uncoded", &[("src/lib.rs", "pub fn target() {}\n")]);
    let store = ::store_handle::Store::open_writer(&::store_location::database_path(repo.root())).unwrap();
    let mut file = store.file_by_path("src/lib.rs").unwrap().unwrap();
    assert!(file.node_count > 0);
    file.errors = Some(vec![::shared_model::ExtractionError {
        message: "other error".into(), file_path: Some("src/lib.rs".into()),
        line: None, column: None, severity: ::shared_model::Severity::Error, code: None,
    }]);
    store.write_batch(&::graph_data::StoreBatch { files: &[file], ..Default::default() }).unwrap();
    let result = handle_callers(&repo.project(), json!({"symbol":"target"}).as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    assert!(result.content[0].text.ends_with("\n\nComplete.\nIndex: no revision write 1"), "{}", result.content[0].text);
}

pub(super) fn tool_completeness_zero_node_parse_error_warning_is_not_indexed() {
    let repo = BlastRepo::new("completeness-warning-only");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write("src/broken.rs", "}\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned_function() {}\n");
    repo.commit("add symbol");
    repo.index();
    // The fixture starts a job it never finishes, so the answer reads incomplete-index.
    ::store_handle::Store::open_writer(&::store_location::database_path(&repo.root)).unwrap().begin_index_job(1_700_000_000_000).unwrap();
    let project = repo.project();
    let broken = project.graph().store().file_by_path("src/broken.rs").unwrap().unwrap();
    let errors = broken.errors.unwrap();
    assert!(!errors.is_empty() && errors.iter().all(|e| e.severity == ::shared_model::Severity::Warning), "{errors:?}");
    assert!(errors.iter().any(|e| e.code.as_deref() == Some("parse_error")), "{errors:?}");
    let mut failures = Vec::new();
    for (label, result) in [
        ("callers", handle_callers(&project, json!({"symbol":"target"}).as_object().unwrap(), None)),
        ("impact", handle_impact(&project, json!({"symbol":"target"}).as_object().unwrap(), None)),
        ("orphans", handle_orphans(&project, json!({"base":"base"}).as_object().unwrap(), None)),
    ] {
        let text = &result.content[0].text;
        if result.is_error || !text.trim_end().ends_with(concat!(
            "May be missing edges: 1 file not in the index; ",
            "the index's last build or sync did not finish\nIndex: no revision write 1"
        )) {
            failures.push(format!("{label}: expected incomplete index and its state; got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
