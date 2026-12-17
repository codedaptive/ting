// codechi:test rit
use super::context_retrieval_fixture::context_retrieval_fixture;
use super::*;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;
use ::search::search::rank::SearchResult;
use std::path::Path;
use std::time::{Duration, SystemTime};
#[test]
fn rit_camel_infix_uses_the_announced_substring_read() {
    let d = context_retrieval_fixture("ctx-camel-channel");
    let mut hits = Vec::new();
    context_camel_matches(
        &d.open(),
        "profileInfo",
        &["profileInfo".into()],
        &mut hits,
        3,
    )
    .unwrap();
    assert!(hits.iter().any(|r| r.node.name == "getProfileInfoV2"));
}

/// Two nodes both named `name`: the product's, and a helper under `optional-skills/`, the path the config names.
fn twin_project(label: &str, name: &str) -> TestProject {
    let rows = [
        Node {
            name: name.into(),
            qualified_name: name.into(),
            ..node("product", NodeKind::Function, "src/meter.rs", Language::Rust)
        },
        Node {
            name: name.into(),
            qualified_name: name.into(),
            ..node(
                "helper",
                NodeKind::Function,
                "optional-skills/scripts/meter.rs",
                Language::Rust,
            )
        },
    ];
    TestProject::with_rows(label, &rows, &[], &[], false)
}

/// Write `ccting.json` as `body` under `root`, its mtime set to `secs` after the epoch, so the reload is seen
/// without a sleep.
fn write_config(root: &Path, body: &str, secs: u64) {
    let path = root.join(::source_files::PROJECT_CONFIG_FILENAME);
    std::fs::write(&path, body).unwrap();
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap();
    let mtime = SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
    file.set_times(std::fs::FileTimes::new().set_modified(mtime))
        .unwrap();
}

fn score_of(hits: &[SearchResult], id: &str) -> f64 {
    hits.iter()
        .find(|hit| hit.node.id == id)
        .unwrap_or_else(|| panic!("{id} is not a hit"))
        .score
}

#[test]
fn rit_deprioritize_config_camel_infix_score_takes_the_path_penalty_before_the_multiplier() {
    let project = twin_project("camel-deprioritize", "getProfileInfoV2");
    let open = project.open();
    let symbols = ["profileInfo".to_string()];
    let mut before = Vec::new();
    context_camel_matches(&open, "profileInfo", &symbols, &mut before, 10).unwrap();
    write_config(project.root(), r#"{"deprioritize": ["optional-skills/"]}"#, 1_900_000_300);
    let mut after = Vec::new();
    context_camel_matches(&open, "profileInfo", &symbols, &mut after, 10).unwrap();
    // One symbol: the camel score is multiplied by (1 + n) with n = 1, so the -15 path penalty costs 30.
    let loss = score_of(&before, "helper") - score_of(&after, "helper");
    assert!((loss - 30.0).abs() < 1e-9, "helper lost {loss}, expected 30");
    assert_eq!(score_of(&before, "product"), score_of(&after, "product"));
}

#[test]
fn rit_deprioritize_config_compound_score_takes_the_path_penalty_once() {
    let project = twin_project("compound-deprioritize", "profileInfoV2");
    let open = project.open();
    let symbols = ["profile".to_string(), "profileInfo".to_string()];
    let mut before = Vec::new();
    context_camel_matches(&open, "profile profileInfo", &symbols, &mut before, 10).unwrap();
    write_config(project.root(), r#"{"deprioritize": ["optional-skills/"]}"#, 1_900_000_301);
    let mut after = Vec::new();
    context_camel_matches(&open, "profile profileInfo", &symbols, &mut after, 10).unwrap();
    // Both names start with both symbols, so the camel channel leaves them to the compound one, which adds the
    // path score once and no multiplier: the -15 path penalty costs 15.
    let loss = score_of(&before, "helper") - score_of(&after, "helper");
    assert!((loss - 15.0).abs() < 1e-9, "helper lost {loss}, expected 15");
    assert_eq!(score_of(&before, "product"), score_of(&after, "product"));
}
