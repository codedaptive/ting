//! Judging one language's run: a missing location or sample is skipped, never passed; an empty graph fails.
use crate::judge_lang_run::judge_lang_run;
use crate::lang_outcome::LangOutcome;

const GOOD: &str =
    "{\"nodeCount\":120,\"languages\":[\"swift\",\"yaml\"],\"dbSizeBytes\":<N>}\n--- exit 0 ---\n";

fn sample_outcomes() {
    crate::cases::check(1, [
        ("a_missing_location_is_skipped",
            ("no-location", None, "swift", LangOutcome::Skipped("LANG_TEST_DIR does not exist".into()))),
        ("a_missing_location_is_skipped_even_beside_a_good_status",
            ("no-location", Some(GOOD), "swift", LangOutcome::Skipped("LANG_TEST_DIR does not exist".into()))),
        ("a_missing_sample_is_skipped",
            ("no-sample", None, "swift", LangOutcome::Skipped("the sample is not checked out at its commit".into()))),
        ("a_failed_index_build_fails",
            ("index-failed", None, "swift", LangOutcome::Failed("the index build failed".into()))),
        ("a_run_with_no_golden_to_compare_with_fails",
            ("no-golden", None, "swift", LangOutcome::Failed("no fork golden to compare with".into()))),
        ("an_answered_run_with_nodes_in_its_language_passes",
            ("answered", Some(GOOD), "swift", LangOutcome::Passed)),
        ("an_empty_graph_fails",
            ("answered", Some("{\"nodeCount\":0,\"languages\":[]}\n--- exit 0 ---\n"), "swift", LangOutcome::Failed("the sample indexes to an empty graph".into()))),
        ("a_graph_without_the_samples_language_fails",
            ("answered", Some(GOOD), "objc", LangOutcome::Failed("objc is not among the indexed languages".into()))),
        ("judge_lang_run_contract_missing_status_fails",
            ("answered", None, "swift", LangOutcome::Failed("no status answer".into()))),
        ("judge_lang_run_contract_unrecognised_status_fails",
            ("answered", Some("Files: 3\n--- exit 0 ---\n"), "swift", LangOutcome::Failed("no status answer".into()))),
        ("judge_lang_run_contract_mcp_empty_graph_fails",
            ("answered", Some("**Ting Status**\n\n**Total nodes:** 0\n\n**Languages:**\n- swift: 1\n--- exit 0 ---\n"), "swift", LangOutcome::Failed("the sample indexes to an empty graph".into()))),
        ("judge_lang_run_contract_mcp_language_with_symbol_suffix_passes",
            ("answered", Some("**Ting Status**\n\n**Total nodes:** 71913\n\n**Languages:**\n- c: 2 (1 with symbols)\n- rust: 869 (862 with symbols)\n- yaml: 12\n--- exit 0 ---\n"), "rust", LangOutcome::Passed)),
        ("judge_lang_run_contract_mcp_language_without_suffix_passes",
            ("answered", Some("**Ting Status**\n\n**Total nodes:** 120\n\n**Languages:**\n- swift: 3\n- yaml: 1\n--- exit 0 ---\n"), "swift", LangOutcome::Passed)),
        ("judge_lang_run_contract_mcp_missing_language_fails",
            ("answered", Some("**Ting Status**\n\n**Total nodes:** 120\n\n**Nodes by Kind:**\n- objc: 934\n\n**Languages:**\n- swift: 3\n- yaml: 1\n--- exit 0 ---\n"), "objc", LangOutcome::Failed("objc is not among the indexed languages".into()))),
        ("an_unknown_state_fails",
            ("odd", None, "swift", LangOutcome::Failed("unknown run state 'odd'".into()))),
    ], |(state, status, language, expected)| {
        assert_eq!(judge_lang_run(state, status, language), expected);
    });
}

case_table! { sample_outcomes, }
