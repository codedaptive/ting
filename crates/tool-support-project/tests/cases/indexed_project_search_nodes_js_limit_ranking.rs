use search_api::SearchRead;
use super::*;

/// Two functions named `usage`: `product` in `src/meter.rs`, and `helper` under `optional-skills/`, the path the
/// config names. Without the config the helper ranks first, its path naming the query.
fn usage_project(label: &str) -> TestProject {
    let at = |id: &str, path: &str| Node { file_path: path.into(), ..named(id, NodeKind::Function, "usage") };
    let rows = [at("product", "src/meter.rs"), at("helper", "optional-skills/usage/scripts/helper.rs")];
    let files = [
        file_record("src/meter.rs", Language::Rust, 1),
        file_record("optional-skills/usage/scripts/helper.rs", Language::Rust, 1),
    ];
    TestProject::with_rows(label, &rows, &[], &files, true)
}

/// Write `ccting.json` under `root`, its mtime at `secs` after the epoch, so a reload is seen
/// without a sleep.
fn write_config(root: &Path, body: &str, secs: u64) {
    let path = root.join(::source_data::PROJECT_CONFIG_FILENAME);
    std::fs::write(&path, body).unwrap();
    let mtime = SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
    std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(mtime))
        .unwrap();
}

/// The ranked ids and scores, for comparing whole answers.
fn ranked(hits: &[SearchResult]) -> Vec<(String, f64)> {
    hits.iter().map(|hit| (hit.node.id.clone(), hit.score)).collect()
}

fn score_of(hits: &[SearchResult], id: &str) -> f64 {
    hits.iter().find(|hit| hit.node.id == id).unwrap_or_else(|| panic!("{id} is not a hit")).score
}

#[test]
fn deprioritize_config_js_limit_ranks_the_deprioritized_symbol_below_the_product_one_as_search_nodes_does() {
    let plain = usage_project("js-limit-deprioritize-plain");
    let configured = usage_project("js-limit-deprioritize-configured");
    write_config(configured.root(), r#"{"deprioritize": ["optional-skills/"]}"#, 1_900_000_200);
    let before = plain.open().search_nodes_js_limit("usage", &[], 10.0).unwrap();
    let open = configured.open();
    let after = open.search_nodes_js_limit("usage", &[], 10.0).unwrap();
    let ids: Vec<&str> = after.iter().map(|hit| hit.node.id.as_str()).collect();
    assert_eq!(ids, ["product", "helper"], "the deprioritized helper ranks below the product");
    let loss = score_of(&before, "helper") - score_of(&after, "helper");
    let expected = deprioritized_loss("usage", "usage");
    assert!((loss - expected).abs() < 1e-9, "helper lost {loss}, expected {expected}");
    assert_eq!(score_of(&before, "product"), score_of(&after, "product"));
    let counted = open.search_nodes("usage", &[], 10).unwrap();
    assert_eq!(ranked(&after), ranked(&counted), "the same ranking search_nodes gives");
}

/// Passes before and after the change by design: the guard that the predicate acts only when a config names a path.
#[test]
fn deprioritize_config_js_limit_without_a_config_keeps_the_order_and_scores() {
    let project = usage_project("js-limit-deprioritize-none");
    let open = project.open();
    let hits = open.search_nodes_js_limit("usage", &[], 10.0).unwrap();
    let ids: Vec<&str> = hits.iter().map(|hit| hit.node.id.as_str()).collect();
    assert_eq!(ids, ["helper", "product"], "the helper's path names the query");
    assert_eq!(ranked(&hits), ranked(&open.search_nodes("usage", &[], 10).unwrap()));
}

#[test]
fn deprioritize_config_js_limit_rereads_the_config_on_each_call_of_one_open_project() {
    let project = usage_project("js-limit-deprioritize-reread");
    let open = project.open();
    let first = ranked(&open.search_nodes_js_limit("usage", &[], 10.0).unwrap());
    write_config(project.root(), r#"{"deprioritize": ["optional-skills/"]}"#, 1_900_000_201);
    let damped = open.search_nodes_js_limit("usage", &[], 10.0).unwrap();
    assert_eq!(damped[0].node.id, "product", "the config written after the first call is read");
    write_config(project.root(), r#"{"deprioritize": []}"#, 1_900_000_202);
    let cleared = ranked(&open.search_nodes_js_limit("usage", &[], 10.0).unwrap());
    assert_eq!(cleared, first, "an emptied list restores the first answer");
}
