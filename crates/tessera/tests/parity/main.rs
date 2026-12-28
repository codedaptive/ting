//! The parity harness's Rust half (the Done checks 1, 2, 4, 6, 7, 9, 11, 12, 13, 14 and 15;
//! crates/tessera/tests/parity/README.md).
//!
//! The shell half (`bin/run-harness.sh` and the other `bin/` scripts, `tool/`, `scenarios/`) runs a tool and keeps
//! its raw answers outside the repo; this half turns raw answers into goldens with the one normaliser, compares two
//! answer sets, judges scenario transcripts, scores answers against the scorecard labels, judges the Done 4
//! (cold index), Done 6 (overlay index), Done 7 (CLI through the server), Done 9 (one VCS library) and Done 11 (Xiu
//! contract) evidence, and judges Tessera's raw answers on completeness, uncertainty and freshness (Done 13, 14 and
//! 15). The harness reaches it through thirteen ignored tests, `harness_normalise`, `harness_compare`,
//! `harness_lang`, `harness_scenarios`, `harness_score`, `harness_done_4`, `harness_done_6`, `harness_done_7`,
//! `harness_done_9`, `harness_done_11`, `harness_done_13`, `harness_done_14` and `harness_done_15`, which read inputs
//! from the environment. Other tests use hand-made answers or local cleanup fixtures, not the real fork or network.
//!
//! The target builds on unix only: the harness runs `sh` scripts, the cleanup fixtures signal and observe process
//! groups through `libc` (`kill`, `waitid`, errno values), and many tests use `std::os::unix` (symlinks, modes,
//! `process_group`). Off unix the target compiles to an empty test crate, so nothing in it reaches `libc`.
#![cfg(unix)]

mod answer_json;
mod answer_key;
mod answer_key_display;
mod answer_key_new;
mod answer_set;
mod answered_set_verdict;
mod answered_verdict;
mod append_burndown;
mod build_parity_outcome;
mod burndown_row;
mod check_correct_answers;
mod cli_only_tools;
mod cli_reference;
mod compare_answer_dirs;
mod compare_answer_sets;
mod core_entries;
mod core_entry;
mod core_tool;
mod core_verdict;
mod correct_answer;
mod correct_failure;
mod correct_failure_display;
mod difference;
mod difference_display;
mod difference_key;
mod done;
#[cfg(test)]
mod jin_ignored_paths;
mod json_core_entries;
mod judge_core_answer;
mod judge_lang_run;
mod judge_scenario_core;
mod k28_tag;
mod known_difference;
mod known_mappings;
mod lang_outcome;
mod lang_outcome_display;
mod lang_summary;
mod load_answer_set;
mod mcp_text_entries;
#[cfg(test)]
mod missing;
mod normalise_answer_dir;
mod normalise_text;
mod output_text_strips;
mod parity_outcome;
mod read_correct_answers;
mod read_known_differences;
mod read_skipped;
mod read_substitutions;
mod render_parity_report;
mod require_compared;
mod run_compare;
mod run_lang;
mod run_normalise;
mod run_scenarios;
mod said_none;
mod scorecard;
mod side_substitutions;
mod skipped_absent;
mod skipped_from;
mod split_better;
mod split_core;
mod split_json_key;
mod split_known;
mod split_left_skipped;
mod split_skipped;
mod split_unchecked_correct;
mod status_text_facts;
mod tally_tools;
#[cfg(test)]
mod test_dir;
#[cfg(test)]
mod test_dir_drop;
#[cfg(test)]
mod test_dir_new;
#[cfg(test)]
mod test_dir_read;
#[cfg(test)]
mod test_dir_write;
mod tool_tally;
mod uncertain_mark;

#[cfg(test)]
mod answer_json_tests;
#[cfg(test)]
mod answer_key_display_tests;
#[cfg(test)]
mod answer_key_new_tests;
#[cfg(test)]
mod answer_key_tests;
#[cfg(test)]
mod answered_set_verdict_tests;
#[cfg(test)]
mod answered_verdict_tests;
#[cfg(test)]
mod append_burndown_tests;
#[cfg(test)]
mod build_parity_outcome_tests;
#[cfg(test)]
mod burndown_row_tests;
#[cfg(test)]
mod check_correct_answers_tests;
#[cfg(test)]
mod cli_only_tools_tests;
#[cfg(test)]
mod cli_reference_tests;
#[cfg(test)]
mod compare_answer_dirs_tests;
#[cfg(test)]
mod compare_answer_sets_tests;
#[cfg(test)]
mod correct_failure_display_tests;
#[cfg(test)]
mod difference_display_tests;
#[cfg(test)]
mod difference_key_tests;
#[cfg(test)]
mod done_core_verdict_tests;
#[cfg(test)]
mod judge_lang_run_tests;
#[cfg(test)]
mod k28_tag_tests;
#[cfg(test)]
mod known_mappings_tests;
#[cfg(test)]
mod lang_outcome_display_tests;
#[cfg(test)]
mod lang_summary_tests;
#[cfg(test)]
mod load_answer_set_tests;
#[cfg(test)]
mod mcp_text_entries_tests;
#[cfg(test)]
mod normalise_answer_dir_tests;
#[cfg(test)]
mod normalise_text_tests;
#[cfg(test)]
mod output_text_strips_tests;
#[cfg(test)]
mod read_correct_answers_tests;
#[cfg(test)]
mod read_known_differences_tests;
#[cfg(test)]
mod read_skipped_tests;
#[cfg(test)]
mod read_substitutions_tests;
#[cfg(test)]
mod render_parity_report_tests;
#[cfg(test)]
mod side_substitutions_tests;
#[cfg(test)]
mod skipped_from_tests;
#[cfg(test)]
mod split_known_tests;
#[cfg(test)]
mod split_skipped_tests;
#[cfg(test)]
mod split_unchecked_correct_tests;
#[cfg(test)]
mod status_text_facts_tests;
#[cfg(test)]
mod tally_tools_tests;
#[cfg(test)]
mod test_dir_new_tests;
#[cfg(test)]
mod unit;

#[cfg(test)]
mod cleanup;

#[cfg(test)]
mod compare_sh_tests;
#[cfg(test)]
mod done_11_sh_tests;
#[cfg(test)]
mod done_15_sh_tests;
#[cfg(test)]
mod done_4_sh_tests;
#[cfg(test)]
mod done_6_sh_tests;
#[cfg(test)]
mod done_7_sh_tests;
#[cfg(test)]
mod done_9_sh_tests;
#[cfg(test)]
mod errors_log_tests;
#[cfg(test)]
mod fork_mcp;
#[cfg(test)]
mod golden_fork_rows_tests;
#[cfg(test)]
mod harness_check_ids_tests;
#[cfg(test)]
mod harness_check_paths_tests;
#[cfg(test)]
mod harness_conf_usage_tests;
#[cfg(test)]
mod index_state_depth_mjs_tests;
mod judge_scenario;
#[cfg(test)]
mod judge_scenario_tests;
#[cfg(test)]
mod judged_tree_sh_tests;
#[cfg(test)]
mod lineage_cases_sh_tests;
#[cfg(test)]
mod lineage_depth_sh_tests;
#[cfg(test)]
mod lineage_fresh_sh_tests;
#[cfg(test)]
mod lineage_read_run_tests;
#[cfg(test)]
mod lineage_ready_sh_tests;
#[cfg(test)]
mod lineage_storage_sh_tests;
#[cfg(test)]
mod lineage_storage_fixtures;
#[cfg(test)]
mod query_hit_mjs_tests;
#[cfg(test)]
mod read_storage_tests;
#[cfg(test)]
mod recorded_branch_mjs_tests;
#[cfg(test)]
mod release_bin_tests;
#[cfg(test)]
mod scenario_steps_tests;
#[cfg(test)]
mod scorecard_harness_sh_tests;
#[cfg(test)]
mod search_files_of_tests;
#[cfg(test)]
mod skipped_absent_tests;
#[cfg(test)]
mod split_left_skipped_tests;
mod steps_not_run;
#[cfg(test)]
mod steps_not_run_tests;
#[cfg(test)]
mod target_dir_tests;
#[cfg(test)]
mod tessera_side;
mod transcript_body;
#[cfg(test)]
mod transcript_body_tests;
mod verdict_judgement;
#[cfg(test)]
mod verdict_judgement_tests;
#[cfg(test)]
mod wait_until_sh_tests;
