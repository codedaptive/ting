//! Each feature runs every named case even when an earlier expectation fails.
use super::*;

#[test]
fn answer_and_scenario_parsing() {
    crate::cases::run(1, &[
        answer_json_tests::CASES,
        cli_only_tools_tests::CASES,
        cli_reference_tests::CASES,
        done_core_verdict_tests::CASES,
        judge_scenario_tests::CASES,
        mcp_text_entries_tests::CASES,
        status_text_facts_tests::CASES,
        steps_not_run_tests::CASES,
        transcript_body_tests::CASES,
        verdict_judgement_tests::CASES,
    ]);
}

#[test]
fn comparison_and_reporting() {
    crate::cases::run(1, &[
        answer_key_display_tests::CASES,
        answer_key_new_tests::CASES,
        answer_key_tests::CASES,
        append_burndown_tests::CASES,
        build_parity_outcome_tests::CASES,
        burndown_row_tests::CASES,
        compare_answer_dirs_tests::CASES,
        compare_answer_sets_tests::CASES,
        correct_failure_display_tests::CASES,
        difference_display_tests::CASES,
        difference_key_tests::CASES,
        k28_tag_tests::CASES,
        load_answer_set_tests::CASES,
        read_skipped_tests::CASES,
        render_parity_report_tests::CASES,
        skipped_absent_tests::CASES,
        skipped_from_tests::CASES,
        split_known_tests::CASES,
        split_left_skipped_tests::CASES,
        split_skipped_tests::CASES,
        split_unchecked_correct_tests::CASES,
        tally_tools_tests::CASES,
        test_dir_new::test_dir_new_tests::CASES,
    ]);
}

#[test]
fn language_verdicts() {
    crate::cases::run(1, &[
        answered_set_verdict_tests::CASES,
        answered_verdict_tests::CASES,
        check_correct_answers_tests::CASES,
        lang_outcome_display_tests::CASES,
        judge_lang_run_tests::CASES,
        lang_summary_tests::CASES,
        read_correct_answers_tests::CASES,
    ]);
}

#[test]
fn harness_drives() {
    crate::cases::run(4, &[
        scenario_steps_tests::CASES,
        compare_sh_tests::CASES,
        errors_log_tests::CASES,
        harness_check_paths_tests::CASES,
        harness_check_ids_tests::CASES,
        harness_conf_usage_tests::CASES,
        judged_tree_sh_tests::CASES,
        release_bin_tests::CASES,
        scorecard_harness_sh_tests::CASES,
        target_dir_tests::CASES,
    ]);
}

#[cfg(target_os = "macos")]
#[test]
fn done_drives() {
    crate::cases::run(3, &[
        done_11_sh_tests::CASES,
        done_15_sh_tests::CASES,
        done_6_sh_tests::CASES,
        done_7_sh_tests::CASES,
        done_9_sh_tests::CASES,
    ]);
}

#[test]
fn goldens_and_normalisation() {
    crate::cases::run(1, &[
        golden_fork_rows_tests::CASES,
        known_mappings_tests::CASES,
        normalise_answer_dir_tests::CASES,
        normalise_text_tests::CASES,
        output_text_strips_tests::CASES,
        read_known_differences_tests::CASES,
        read_substitutions_tests::CASES,
        side_substitutions_tests::CASES,
    ]);
}
