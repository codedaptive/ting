// codechi:test rit
use serde_json::json;
use source_files::MAX_SOURCE_FILE_SIZE_BYTES;
use tool_nav::handlers::callers::handle_callers::handle_callers;
use tool_nav::handlers::impact::handle_impact::handle_impact;
use tool_orphans::handlers::orphans::handle_orphans;

use crate::blast_repo::BlastRepo;

fn grow(repo: &BlastRepo, path: &str) {
    std::fs::OpenOptions::new().write(true).open(repo.root.join(path)).unwrap()
        .set_len(MAX_SOURCE_FILE_SIZE_BYTES + 1).unwrap();
}

fn extension_case(tool: &str) {
    let repo = BlastRepo::new(&format!("oversize-extension-{tool}"));
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write("src/big.rs", "pub fn big() {}\n");
    grow(&repo, "src/big.rs");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned() {}\n");
    repo.commit("add symbol");
    repo.index();
    let project = repo.project();
    let file = project.graph().store().file_by_path("src/big.rs").unwrap().unwrap();
    assert!(file.errors.unwrap().iter().any(|e| e.code.as_deref() == Some("size_exceeded")));
    let args = json!({"symbol":"target", "base":"base"});
    let result = match tool {
        "callers" => handle_callers(&project, args.as_object().unwrap(), None),
        "callers-not-found" => handle_callers(&project, json!({"symbol":"absent"}).as_object().unwrap(), None),
        "impact" => handle_impact(&project, args.as_object().unwrap(), None),
        "orphans" => handle_orphans(&project, args.as_object().unwrap(), None),
        _ => unreachable!(),
    };
    let answer = &result.content[0].text;
    assert!(!result.is_error, "{tool}: {answer}");
    assert!(answer.lines().any(|line| line == "May be missing edges: 1 file not in the index"), "{tool}: {answer}");
}

macro_rules! extension_rows {
    ($($name:ident: $tool:literal),+ $(,)?) => {
        $(#[test] fn $name() { extension_case($tool); })+
    };
}
extension_rows!(
    callers_extension: "callers",
    callers_not_found_extension: "callers-not-found",
    impact_extension: "impact",
    orphans_extension: "orphans",
);

fn configured_index(repo: &BlastRepo) {
    let db = store::location::database_path(&repo.root);
    let store = store::Store::open_writer(&db).unwrap();
    let mut search = search::search::corpus::SearchWriter::open(&store::location::search_index_file_path(&db)).unwrap();
    let options = index::IndexOptions {
        scan: Some(source_files::load_scan_config(&repo.root)), threads: 1, ..Default::default()
    };
    assert!(index::index_repo(&repo.root, &store, &options, &mut search, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
}

fn callers_not_indexed(repo: &BlastRepo) -> usize {
    let result = handle_callers(&repo.project(), json!({"symbol":"target"}).as_object().unwrap(), None);
    let answer = &result.content[0].text;
    assert!(!result.is_error, "{answer}");
    if answer.lines().any(|line| line == "Complete.") { return 0; }
    let detail = answer.lines().find_map(|line| line.strip_prefix("May be missing edges: ")).unwrap();
    let reason = detail.split("; ").find(|part| part.ends_with(" not in the index")).unwrap();
    reason.split_whitespace().next().unwrap().parse().unwrap()
}

#[test]
fn callers_override_mapped_extension() {
    let repo = BlastRepo::new("oversize-override");
    repo.write("ccting.json", r#"{"extensions":{".tmpl":"typescript"}}"#);
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write("templates/page.tmpl", "export function page() {}\n");
    repo.commit("base");
    configured_index(&repo);
    let before = callers_not_indexed(&repo);
    grow(&repo, "templates/page.tmpl");
    configured_index(&repo);
    let project = repo.project();
    let file = project.graph().store().file_by_path("templates/page.tmpl").unwrap().unwrap();
    assert!(file.errors.unwrap().iter().any(|e| e.code.as_deref() == Some("size_exceeded")));
    drop(project);
    assert_eq!(callers_not_indexed(&repo), before + 1, "one mapped source file grew over the limit");
}
