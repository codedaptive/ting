// codechi:test rit
//! `IndexedProject::deprioritized_paths`: a call-local snapshot of the `ccting.json` `deprioritize` predicate.
//! Absolute paths are lexically normalized and made root-relative; relative paths are passed as supplied.
//! Empty paths, the root itself, absolute paths outside it and relative paths starting with `..` plus a separator
//! (or equal to `..`) are rejected before pattern matching.

use std::path::Path;
use std::time::{Duration, SystemTime};

use super::test_project::{node, TestProject};
use ::shared::Language;
use ::shared::NodeKind;
use ::search::search::scoring::name_match_bonus;
use ::search::search::scoring::DEPRIORITIZED_NAME_BONUS_SCALE;

/// What a deprioritized node loses against the same node undeprioritized: 15 points from the off-target path penalty,
/// plus `bonus - round(bonus × DEPRIORITIZED_NAME_BONUS_SCALE)` from name-bonus damping.
pub(super) fn deprioritized_loss(query: &str, name: &str) -> f64 {
    let bonus = f64::from(name_match_bonus(name, query));
    15.0 + bonus - (bonus * DEPRIORITIZED_NAME_BONUS_SCALE).round()
}

fn project_with_config(label: &str, body: &str, secs: u64) -> TestProject {
    let project = TestProject::with_rows(
        label,
        &[node("a", NodeKind::Function, "src/a.rs", Language::Rust)],
        &[],
        &[],
        false,
    );
    write_config(project.root(), body, secs);
    project
}

/// Write `ccting.json` as `body` under `root`, its mtime set to `secs` after the epoch.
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

#[test]
fn rit_deprioritize_config_predicate_matches_absolute_and_relative_paths_under_the_root() {
    let project = project_with_config(
        "deprioritized-paths-match",
        r#"{"deprioritize": ["optional-skills/"]}"#,
        1_900_000_400,
    );
    let open = project.open();
    let is_deprioritized = open
        .deprioritized_paths()
        .expect("a config naming a pattern gives a predicate");
    assert!(is_deprioritized("optional-skills/usage/scripts/usage_calc.ts"));
    let absolute = project.root().join("optional-skills/usage/scripts/usage_calc.ts");
    assert!(is_deprioritized(&absolute.to_string_lossy()));
    assert!(!is_deprioritized("apps/desktop/meter/meter.ts"));
}

#[test]
fn rit_deprioritize_config_predicate_matches_normalized_paths_under_the_root() {
    let project = project_with_config(
        "deprioritized-paths-normalized",
        r#"{"deprioritize": ["optional-skills/"]}"#,
        1_900_000_404,
    );
    let open = project.open();
    let is_deprioritized = open.deprioritized_paths().unwrap();
    assert!(is_deprioritized("optional-skills/usage/scripts/usage_calc.ts"));
    let absolute = project.root().join("optional-skills/./usage/scripts/usage_calc.ts");
    assert!(is_deprioritized(&absolute.to_string_lossy()));
}

#[test]
fn rit_deprioritize_config_predicate_rejects_the_empty_path_the_root_and_paths_outside_it() {
    let project = project_with_config(
        "deprioritized-paths-reject",
        r#"{"deprioritize": ["optional-skills/"]}"#,
        1_900_000_401,
    );
    let open = project.open();
    let is_deprioritized = open.deprioritized_paths().unwrap();
    assert!(!is_deprioritized(""));
    assert!(!is_deprioritized(&project.root().to_string_lossy()));
    assert!(!is_deprioritized("/elsewhere/optional-skills/usage_calc.ts"));
}

#[test]
fn rit_deprioritize_config_predicate_never_matches_a_path_that_leaves_the_root_under_a_wildcard() {
    let project = project_with_config(
        "deprioritized-paths-escape",
        r#"{"deprioritize": ["**/*.ts"]}"#,
        1_900_000_405,
    );
    let open = project.open();
    let is_deprioritized = open.deprioritized_paths().unwrap();
    assert!(is_deprioritized("apps/desktop/meter/meter.ts"));
    assert!(!is_deprioritized("../escape/apps/desktop/meter/meter.ts"));
    let absolute = project.root().join("../escape/apps/desktop/meter/meter.ts");
    assert!(!is_deprioritized(&absolute.to_string_lossy()));
}

#[test]
fn rit_deprioritize_config_predicate_is_read_once_per_call_and_a_later_config_reaches_the_next_call() {
    let project = project_with_config(
        "deprioritized-paths-snapshot",
        r#"{"deprioritize": ["optional-skills/"]}"#,
        1_900_000_402,
    );
    let open = project.open();
    let first = open.deprioritized_paths().unwrap();
    write_config(project.root(), r#"{"deprioritize": ["apps/"]}"#, 1_900_000_403);
    assert!(first("optional-skills/usage_calc.ts"));
    let second = open.deprioritized_paths().unwrap();
    assert!(!second("optional-skills/usage_calc.ts"));
    assert!(second("apps/desktop/meter/meter.ts"));
}

#[test]
fn rit_deprioritize_config_predicate_is_absent_without_a_pattern() {
    let project = TestProject::with_rows(
        "deprioritized-paths-none",
        &[node("a", NodeKind::Function, "src/a.rs", Language::Rust)],
        &[],
        &[],
        false,
    );
    assert!(project.open().deprioritized_paths().is_none());
}
