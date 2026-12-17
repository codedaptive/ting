use super::*;

pub(super) fn nav_footer(which: &str) {
    let repo = indexed(which);
    let project = repo.project();
    let writes = writer(repo.root()).write_count().unwrap();
    let args = json!({"symbol":"target"});
    let result = match which {
        "callers" => handle_callers(&project, args.as_object().unwrap(), None),
        "impact" => handle_impact(&project, args.as_object().unwrap(), None),
        _ => unreachable!(),
    };
    assert!(!result.is_error, "{:?}", result.content);
    assert!(result.content[0].text.ends_with(&format!("\n\nComplete.\nIndex: {REVISION} write {writes}")), "{}", result.content[0].text);
}

pub(super) fn orphan_footer(format: &str) {
    let repo = BlastRepo::new("index-state-orphans");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned() {}\n");
    repo.commit("add");
    repo.index();
    let head = Command::new("git").current_dir(&repo.root).args(["rev-parse", "HEAD"]).output().unwrap();
    assert!(head.status.success());
    let revision = String::from_utf8(head.stdout).unwrap().trim().to_owned();
    let writes = finish(&writer(&repo.root), &revision);
    let project = repo.project();
    let args = json!({"base":"base", "format":format});
    let result = handle_orphans(&project, args.as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    if format == "text" {
        assert!(text.ends_with(&format!("Complete.\nIndex: {revision} write {writes}\n")), "{text}");
    } else {
        let value: Value = serde_json::from_str(text).unwrap();
        assert_eq!(value["indexState"], json!([{"folder":repo.root.to_string_lossy(),"revision":revision,"writes":writes}]));
        assert!(text.find("\"completeness\"").unwrap() < text.find("\"indexState\"").unwrap());
        let state = &text[text.find("\"indexState\"").unwrap()..];
        assert!(state.find("\"folder\"").unwrap() < state.find("\"revision\"").unwrap());
        assert!(state.find("\"revision\"").unwrap() < state.find("\"writes\"").unwrap());
    }
}

pub(super) fn zit_index_state_orphans_json_layers_top_first() {
    let base = indexed("layer-base");
    let repo = BlastRepo::new("layer-orphans");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", SOURCE);
    repo.commit("add");
    let head = Command::new("git").current_dir(&repo.root).args(["rev-parse", "HEAD"]).output().unwrap();
    assert!(head.status.success());
    let revision = String::from_utf8(head.stdout).unwrap().trim().to_owned();
    let base_writes = writer(base.root()).write_count().unwrap();
    let layer = ::store_overlay::LayeredStore::create(
        &database_path(&repo.root),
        Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
    ).unwrap();
    layer.begin_index_job(AT).unwrap();
    let (_, writes) = layer.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, &revision)], AT).unwrap();
    drop(layer);
    let project = ::tool_support_project::IndexedProject::open_overlay(&repo.root, &[base.root().to_path_buf()]).unwrap();
    let nav_args = json!({"symbol":"target"});
    let nav = handle_callers(&project, nav_args.as_object().unwrap(), None);
    assert!(!nav.is_error, "{:?}", nav.content);
    assert!(nav.content[0].text.ends_with(&format!("\nIndex: {revision} write {writes}\nIndex: {REVISION} write {base_writes}")), "{}", nav.content[0].text);
    let args = json!({"base":"base", "format":"json"});
    let result = handle_orphans(&project, args.as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    let value: Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert_eq!(value["indexState"], json!([
        {"folder":repo.root.to_string_lossy(),"revision":revision,"writes":writes},
        {"folder":base.root().to_string_lossy(),"revision":REVISION,"writes":base_writes}
    ]));
}
