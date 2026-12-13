//! Each feature runs every named case even when an earlier expectation fails.
use super::*;

#[test]
fn core_answers_and_differences() {
    crate::cases::run(1, &[
        build_parity_outcome_core_tests::CASES,
        core_entries_tests::CASES,
        core_tool_tests::CASES,
        json_core_entries_tests::CASES,
        judge_core_answer_tests::CASES,
        judge_scenario_core_tests::CASES,
        mcp_text_entries_core_shapes_tests::CASES,
        normalise_text_tests::CASES,
        output_text_strips_tests::CASES,
        read_known_differences_tests::CASES,
        require_compared_tests::CASES,
        said_none_tests::CASES,
        split_better_tests::CASES,
        split_core_tests::CASES,
        split_json_key_tests::CASES,
        split_known_tests::CASES,
    ]);
}

#[test]
fn xiu_contract() {
    crate::cases::run(1, &[
        done_xiu_answer_values_tests::CASES,
        done_xiu_case_json_tests::CASES,
        done_xiu_check_hash_tests::CASES,
        done_xiu_check_span_tests::CASES,
        done_xiu_imports_answer_tests::CASES,
        done_xiu_inline_check_answer_tests::CASES,
        done_xiu_judge_candidates_tests::CASES,
        done_xiu_judge_changed_tests::CASES,
        done_xiu_judge_cli_forms_tests::CASES,
        done_xiu_judge_index_writes_tests::CASES,
        done_xiu_judge_listing_tests::CASES,
        done_xiu_judge_stale_tests::CASES,
        done_xiu_judge_symbol_tests::CASES,
        done_xiu_judge_symbols_in_tests::CASES,
        done_xiu_judge_unserved_tests::CASES,
        done_xiu_judge_writes_tests::CASES,
        done_xiu_listed_tools_tests::CASES,
        done_xiu_manifest_changes_tests::CASES,
        done_xiu_mcp_result_text_tests::CASES,
        done_xiu_module_path_answer_tests::CASES,
        done_xiu_orphaned_by_answer_tests::CASES,
        done_xiu_parse_check_answer_tests::CASES,
        done_xiu_reachable_answer_tests::CASES,
        done_xiu_read_facts_tests::CASES,
        done_xiu_references_answer_tests::CASES,
        done_xiu_render_done_11_tests::CASES,
        done_xiu_review_items_tests::CASES,
        done_xiu_summary_line_tests::CASES,
        done_xiu_xiu_owner_display_tests::CASES,
    ]);
}

#[test]
fn scorecard() {
    crate::cases::run(1, &[
        scorecard_add_bands_tests::CASES,
        scorecard_add_tally_tests::CASES,
        scorecard_answer_entries_tests::CASES,
        scorecard_band_tally_tests::CASES,
        scorecard_confidence_band_tests::CASES,
        scorecard_json_returned_entries_tests::CASES,
        scorecard_match_entries_tests::CASES,
        scorecard_read_labels_tests::CASES,
        scorecard_reason_kinds_tests::CASES,
        scorecard_render_scorecard_tests::CASES,
        scorecard_render_scorecard_text_tests::CASES,
        scorecard_score_example_tests::CASES,
        scorecard_strip_marks_tests::CASES,
        scorecard_sum_scores_tests::CASES,
        scorecard_text_returned_entries_tests::CASES,
    ]);
}
