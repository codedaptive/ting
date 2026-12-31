// codechi:test zit
//! Judging one language's run: a missing location or sample is skipped, never passed; an empty graph fails.
use crate::judge_lang_run::judge_lang_run;
use crate::lang_outcome::LangOutcome;

const GOOD: &str =
    "{\"nodeCount\":120,\"languages\":[\"swift\",\"yaml\"],\"dbSizeBytes\":<N>}\n--- exit 0 ---\n";

#[test]
fn a_missing_location_is_skipped() {
    assert_eq!(
        judge_lang_run("no-location", None, "swift"),
        LangOutcome::Skipped("LANG_TEST_DIR does not exist".into())
    );
}

#[test]
fn a_missing_location_is_skipped_even_beside_a_good_status() {
    assert!(matches!(
        judge_lang_run("no-location", Some(GOOD), "swift"),
        LangOutcome::Skipped(_)
    ));
}

#[test]
fn a_missing_sample_is_skipped() {
    assert!(matches!(
        judge_lang_run("no-sample", None, "swift"),
        LangOutcome::Skipped(_)
    ));
}

#[test]
fn a_failed_index_build_fails() {
    assert!(matches!(
        judge_lang_run("index-failed", None, "swift"),
        LangOutcome::Failed(_)
    ));
}

#[test]
fn a_run_with_no_golden_to_compare_with_fails() {
    assert_eq!(
        judge_lang_run("no-golden", None, "swift"),
        LangOutcome::Failed("no fork golden to compare with".into())
    );
}

#[test]
fn an_answered_run_with_nodes_in_its_language_passes() {
    assert_eq!(
        judge_lang_run("answered", Some(GOOD), "swift"),
        LangOutcome::Passed
    );
}

#[test]
fn an_empty_graph_fails() {
    let empty = "{\"nodeCount\":0,\"languages\":[]}\n--- exit 0 ---\n";
    assert_eq!(
        judge_lang_run("answered", Some(empty), "swift"),
        LangOutcome::Failed("the sample indexes to an empty graph".into())
    );
}

#[test]
fn a_graph_without_the_samples_language_fails() {
    assert_eq!(
        judge_lang_run("answered", Some(GOOD), "objc"),
        LangOutcome::Failed("objc is not among the indexed languages".into())
    );
}

#[test]
fn judge_lang_run_contract_missing_status_fails() {
    assert_eq!(
        judge_lang_run("answered", None, "swift"),
        LangOutcome::Failed("no status answer".into())
    );
}

#[test]
fn judge_lang_run_contract_unrecognised_status_fails() {
    assert_eq!(
        judge_lang_run("answered", Some("Files: 3\n--- exit 0 ---\n"), "swift"),
        LangOutcome::Failed("no status answer".into())
    );
}

#[test]
fn judge_lang_run_contract_mcp_empty_graph_fails() {
    let status = "**Ting Status**\n\n**Total nodes:** 0\n\n**Languages:**\n- swift: 1\n--- exit 0 ---\n";
    assert_eq!(
        judge_lang_run("answered", Some(status), "swift"),
        LangOutcome::Failed("the sample indexes to an empty graph".into())
    );
}

#[test]
fn judge_lang_run_contract_mcp_language_with_symbol_suffix_passes() {
    let status = "**Ting Status**\n\n**Total nodes:** 71913\n\n**Languages:**\n- c: 2 (1 with symbols)\n- rust: 869 (862 with symbols)\n- yaml: 12\n--- exit 0 ---\n";
    assert_eq!(judge_lang_run("answered", Some(status), "rust"), LangOutcome::Passed);
}

#[test]
fn judge_lang_run_contract_mcp_language_without_suffix_passes() {
    let status = "**Ting Status**\n\n**Total nodes:** 120\n\n**Languages:**\n- swift: 3\n- yaml: 1\n--- exit 0 ---\n";
    assert_eq!(judge_lang_run("answered", Some(status), "swift"), LangOutcome::Passed);
}

#[test]
fn judge_lang_run_contract_mcp_missing_language_fails() {
    let status = "**Ting Status**\n\n**Total nodes:** 120\n\n**Nodes by Kind:**\n- objc: 934\n\n**Languages:**\n- swift: 3\n- yaml: 1\n--- exit 0 ---\n";
    assert_eq!(
        judge_lang_run("answered", Some(status), "objc"),
        LangOutcome::Failed("objc is not among the indexed languages".into())
    );
}

#[test]
fn an_unknown_state_fails() {
    assert_eq!(
        judge_lang_run("odd", None, "swift"),
        LangOutcome::Failed("unknown run state 'odd'".into())
    );
}
