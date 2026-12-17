use ::shared_model::Language;
use ::shared_model::NodeKind as K;
use graph_lookup::lookup_symbol_nodes;
use graph_lookup::SymbolLookupResult;
use project_fake::FakeProject;
use graph_lookup::ProjectLookup;
use shared_model::fixtures::node;

fn project(nodes: Vec<shared_model::Node>) -> FakeProject {
    FakeProject::with_rows("/fixture", &graph_data::StoreBatch { nodes: &nodes, ..Default::default() }).unwrap()
}

fn rust_workspace() -> FakeProject {
    let rs = Language::Rust;
    let f = |path: &str| node(&format!("file:{path}"), K::File, path.rsplit('/').next().unwrap(), path, path, rs, 1);
    let func = |id: &str, name: &str, path: &str, line| node(id, K::Function, name, name, path, rs, line);
    project(vec![
        f("src/lib.rs"),
        f("src/configurator/mod.rs"),
        f("src/configurator/stage_apply.rs"),
        f("src/configurator/stage_detect.rs"),
        f("src/scheduler.rs"),
        func("apply_run", "run", "src/configurator/stage_apply.rs", 1),
        func("render", "render_and_write", "src/configurator/stage_apply.rs", 6),
        func("detect_run", "run", "src/configurator/stage_detect.rs", 1),
        func("due", "run_due_tasks", "src/scheduler.rs", 1),
    ])
}

fn ids(r: &SymbolLookupResult) -> Vec<&str> {
    r.nodes.iter().map(|n| n.id.as_str()).collect()
}

#[test]
fn module_qualified_rust_names_pick_their_module() {
    let host = rust_workspace();
    for q in [
        "stage_apply::run",
        "configurator::stage_apply::run",
        "crate::configurator::stage_apply::run",
        "configurator/stage_apply/run",
    ] {
        let r = lookup_symbol_nodes(&ProjectLookup(&host), q, None);
        assert_eq!(ids(&r), ["apply_run"], "{q}");
        assert!(!r.ambiguous);
    }
}

#[test]
fn a_bare_name_is_every_exact_definition_and_ambiguous() {
    let r = lookup_symbol_nodes(&ProjectLookup(&rust_workspace()), "run", None);
    assert_eq!(ids(&r), ["apply_run", "detect_run"]);
    assert!(r.ambiguous);
}

#[test]
fn unknown_or_fuzzy_names_resolve_to_nothing() {
    let host = rust_workspace();
    for q in ["stage_apply::nonexistent_fn", "run_due", "missing::run"] {
        assert_eq!(lookup_symbol_nodes(&ProjectLookup(&host), q, None), SymbolLookupResult { nodes: vec![], ambiguous: false }, "{q}");
    }
}

#[test]
fn a_file_basename_is_found_through_the_search() {
    let r = lookup_symbol_nodes(&ProjectLookup(&rust_workspace()), "stage_apply", None);
    assert_eq!(ids(&r), ["file:src/configurator/stage_apply.rs"]);
}

#[test]
fn keepers_come_before_generated_stubs_in_a_stable_order() {
    let go = Language::Go;
    let host = project(vec![
        node("a", K::Function, "Get", "Get", "api/a.pb.go", go, 1),
        node("b", K::Function, "Get", "Get", "api/b.go", go, 1),
        node("c", K::Function, "Get", "Get", "api/c.pb.go", go, 1),
        node("d", K::Function, "Get", "Get", "api/d.go", go, 1),
    ]);
    assert_eq!(ids(&lookup_symbol_nodes(&ProjectLookup(&host), "Get", None)), ["b", "d", "a", "c"]);
}

#[test]
fn lookup_host() {
    use graph_reader::contracts::rows::file;
    let mut flagged = file("src/send.go", Language::Go);
    flagged.generated = Some(true);
    let nodes = [node("send", K::Function, "Send", "Send", &flagged.path, Language::Go, 1)];
    let rows = graph_data::StoreBatch { nodes: &nodes, files: &[flagged], ..Default::default() };
    let project = FakeProject::with_rows("/fixture", &rows).unwrap();
    graph_lookup::contracts::host(&ProjectLookup(&project));
}

#[test]
fn qualified_fallback_matches_only_the_requested_owner() {
    use graph_lookup::{is_qualified_symbol, last_qualifier_part, qualified_symbol_matches};
    let project = project(vec![node("pay", K::Method, "Pay", "Account::Pay", "pay.rs", Language::Rust, 1)]);
    let host = ProjectLookup(&project);
    assert!(!is_qualified_symbol("Pay"));
    assert!(is_qualified_symbol("Account::Pay"));
    assert_eq!(last_qualifier_part("Account::Pay"), "Pay");
    assert_eq!(qualified_symbol_matches(&host, "Account::Pay", None)[0].id, "pay");
    assert!(qualified_symbol_matches(&host, "Other::Pay", None).is_empty());
}
