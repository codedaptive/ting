//! The parity harness's Rust half (the Done checks 1, 2, 4, 6, 7, 9, 11, 12, 13, 14 and 15;
//! crates/tessera-parity/tests/parity/README.md).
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

// The scorecard uses the real predicate. Linking all of tool-support here would
// register every parity test on the index, extraction and resolution crates.
#[path = "../../../tool-support/src/queries_shared/declared_instance_confidence.rs"]
mod declared_instance_confidence;
use declared_instance_confidence::DECLARED_INSTANCE_CONFIDENCE;
#[path = "../../../tool-support/src/queries_shared/is_candidate_edge.rs"]
mod is_candidate_edge;

#[macro_use]
mod cases;
mod append_burndown;
mod build_parity_outcome;
mod burndown_row;
mod k28_tag;
mod parity_outcome;
mod read_skipped;
mod render_parity_report;
mod split_skipped;
mod split_left_skipped;
mod skipped_absent;
mod tally_tools;
mod tool_tally;
mod answered_set_verdict;
mod answered_verdict;
mod answer_json;
mod answer_key;
mod answer_key_display;
mod answer_key_new;
mod answer_set;
mod check_correct_answers;
mod cli_only_tools;
mod cli_reference;
mod compare_answer_dirs;
mod compare_answer_sets;
mod core_entry;
mod core_entries;
mod core_tool;
mod core_verdict;
mod json_core_entries;
mod judge_core_answer;
mod said_none;
mod judge_scenario_core;
mod split_better;
mod split_core;
mod correct_answer;
mod correct_failure;
mod correct_failure_display;
mod difference;
mod difference_display;
mod difference_key;
mod judge_lang_run;
mod known_difference;
mod known_mappings;
mod lang_outcome;
mod lang_outcome_display;
mod lang_summary;
mod load_answer_set;
mod mcp_text_entries;
mod normalise_answer_dir;
mod normalise_text;
mod output_text_strips;
mod uncertain_mark;
mod read_correct_answers;
mod read_known_differences;
mod read_substitutions;
mod require_compared;
mod run_compare;
mod run_lang;
mod run_normalise;
mod run_scenarios;
mod done;
mod scorecard;
mod side_substitutions;
mod skipped_from;
mod split_json_key;
mod split_known;
mod split_unchecked_correct;
mod status_text_facts;
mod missing;
mod test_dir;
mod test_dir_drop;
mod test_dir_new;
mod test_dir_read;
mod test_dir_write;

#[path = "unit/mod.rs"]
mod answer_unit;

mod cleanup;

mod fork_mcp;
mod tessera_side;
mod verdict_judgement;
mod judge_scenario;
mod steps_not_run;
mod transcript_body;
#[path = "features.rs"]
mod answers;

include!("answer_cases.rs");
