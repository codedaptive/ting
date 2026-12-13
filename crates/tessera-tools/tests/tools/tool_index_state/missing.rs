use super::*;

pub(super) fn stale_file((which, format): (&str, &str)) {
    let repo = indexed(which);
    let path = repo.root().join("src/lib.rs");
    let original = std::fs::metadata(&path).unwrap();
    let changed = SOURCE.replace("target();", "targex();");
    assert_eq!(SOURCE.len(), changed.len());
    std::fs::write(&path, changed).unwrap();
    let file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.set_times(std::fs::FileTimes::new().set_modified(original.modified().unwrap())).unwrap();
    let project = repo.project();
    let writes = writer(repo.root()).write_count().unwrap();
    let args = json!({"symbol":"target", "format":format});
    let result = match which {
        "callers" => handle_callers(&project, args.as_object().unwrap(), None),
        "impact" => handle_impact(&project, args.as_object().unwrap(), None),
        "callees" => handle_callees(&project, args.as_object().unwrap(), None),
        _ => unreachable!(),
    };
    assert!(!result.is_error);
    let text = &result.content[0].text;
    if format == "json" {
        let value: Value = serde_json::from_str(text).unwrap();
        assert_eq!(value["indexState"], json!([{"folder":repo.root().to_string_lossy(),"revision":REVISION,"writes":writes}]));
        assert_eq!(value["staleFiles"], json!(["src/lib.rs"]));
        assert!(value["completeness"]["reasons"].as_array().unwrap().contains(&json!({"kind":"stale", "detail":"1 file differs on disk from the index: src/lib.rs"})));
        assert!(!text.contains("✗"), "{text}");
    } else {
        let detail = if which == "callees" { "\n" } else { "May be missing edges: 1 file differs on disk from the index: src/lib.rs\n" };
        assert!(text.ends_with(&format!("{detail}Stale: src/lib.rs\nIndex: {REVISION} write {writes}")), "{text}");
    }
}

pub(super) fn missing_symbol((which, incomplete): (&str, bool)) {
    let repo = indexed(which);
    let store = writer(repo.root());
    let writes = store.write_count().unwrap();
    if incomplete {
        store.begin_index_job(AT).unwrap();
    }
    // A missing symbol uses no files, even when the indexed file has changed.
    std::fs::write(repo.root().join("src/lib.rs"), "changed on disk").unwrap();
    let project = repo.project();
    let args = json!({"symbol":"zzzqqq"});
    let result = match which {
        "callers" => handle_callers(&project, args.as_object().unwrap(), None),
        "impact" => handle_impact(&project, args.as_object().unwrap(), None),
        "callees" => handle_callees(&project, args.as_object().unwrap(), None),
        _ => unreachable!(),
    };
    let line = if incomplete {
        "May be missing edges: the index's last build or sync did not finish\n"
    } else if which == "callees" { "" } else { "Complete.\n" };
    assert!(!result.is_error);
    assert_eq!(result.content[0].text, format!("No symbol \"zzzqqq\" found in the index\n\n{line}Index: {REVISION} write {writes}"));
}
