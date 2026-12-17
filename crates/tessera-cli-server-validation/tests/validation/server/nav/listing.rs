//! `node` and `files` end to end through the binary (fork `codegraph.ts` 1872-2090 at `4fdda779`; `cli-node-command.test.ts`,
//! `cli-no-color.test.ts`): what each prints for the shared fixture, against the owners' answers for the same index.

mod node;
use node::*;
mod files;
use files::*;
mod color_and_help;
use color_and_help::*;

use super::support::{fixture, language, masked, ccting, with_state, Outcome, Project};
use crate::process_slot::process_slot;
use serde_json::{json, Value};
use ::cli_support_terminal::{ASCII_GLYPHS, UNICODE_GLYPHS};
use ::host_lock_index::writer_pid_path;
use ::host_lock_rebuild::REBUILD_LOCK_FILE;
use ::shared::test_support::TempDir;
use ::shared::PROGRAM_NAME;
use graph_data::DEFAULT_INDEX_DIR;

fn ok(out: String) -> Outcome {
    Outcome { code: 0, out, err: String::new() }
}

/// A successful text answer `answer`, ended with its masked index state (compare it with a `masked` run).
fn ok_text(answer: String) -> Outcome {
    ok(with_state(&answer))
}

/// `node <args> -p <fixture>` must print exactly what `handle_node` answers for `handler_args`.
fn node_matches(args: &[&str], handler_args: Value) -> String {
    let p = fixture();
    let repo = p.repo_text();
    let mut argv = vec!["node"];
    argv.extend_from_slice(args);
    argv.extend(["-p", repo.as_str()]);
    let (code, out) = p.node_answer(handler_args.clone());
    assert_eq!(p.run(&argv), Outcome { code, out: out.clone(), err: String::new() }, "{args:?} as {handler_args}");
    out
}

/// ` (<language>, <n> symbols)` of a fixture path.
fn meta(path: &str) -> String {
    let (lang, count) = &fixture().metadata()[path];
    format!(" ({lang}, {count} symbols)")
}

fn count(path: &str) -> u32 {
    fixture().metadata()[path].1
}

fn full_tree(g: &::cli_support_terminal::Glyphs) -> String {
    let (b, l, p) = (g.tree_branch, g.tree_last, g.tree_pipe);
    format!(
        "\nProject Structure (6 files):\n\n\
         {b}a\n{p}{l}state.ts{}\n\
         {b}b\n{p}{l}state.ts{}\n\
         {b}lib\n{p}{l}helper.py{}\n\
         {b}src\n{p}{b}deep\n{p}{p}{l}inner.ts{}\n{p}{l}util.ts{}\n\
         {l}Zeta.ts{}\n\n",
        meta("a/state.ts"), meta("b/state.ts"), meta("lib/helper.py"),
        meta("src/deep/inner.ts"), meta("src/util.ts"), meta("Zeta.ts")
    )
}

const FLAT_ORDER: [&str; 6] = ["a/state.ts", "b/state.ts", "lib/helper.py", "src/deep/inner.ts", "src/util.ts", "Zeta.ts"];

fn flat_bare(paths: &[&str]) -> String {
    let lines: String = paths.iter().map(|p| format!("  {p}\n")).collect();
    format!("\nFiles ({}):\n\n{lines}\n", paths.len())
}

#[test]
fn node_and_file_listing() {
    let _slot = process_slot(false);
    let _fixtures = super::support::Fixtures;
    check_cases![
        validation_node_file_mode_by_option_reads_the_file_with_line_numbers,
        validation_node_a_path_like_name_is_file_mode_with_backslashes_made_forward,
        validation_node_a_path_with_a_line_suffix_reads_the_file_and_a_missing_one_is_a_miss,
        validation_node_a_bare_name_is_symbol_mode_with_the_body,
        validation_node_a_symbol_pinned_to_a_file_prints_that_definition_with_its_body,
        validation_node_symbols_only_reaches_the_file_view,
        validation_node_an_error_answer_is_printed_on_stdout_and_exits_1,
        validation_node_offset_and_limit_parse_as_parse_int_and_drop_what_the_handler_would,
        validation_node_an_infinite_offset_prints_the_forks_number,
        validation_node_with_neither_name_nor_file_asks_for_one_even_without_an_index,
        validation_node_and_files_without_an_index_say_so,
        validation_flag_errors_are_commanders_through_the_binary,
        validation_files_prints_the_tree_by_default_directories_first_in_locale_order,
        validation_files_resolves_the_project_from_a_subfolder_or_a_relative_path,
        validation_files_flat_lists_every_path_in_locale_order_with_metadata,
        validation_files_grouped_lists_languages_by_count_then_paths_in_locale_order,
        validation_files_filter_is_a_plain_path_prefix,
        validation_files_pattern_is_the_forks_unanchored_glob,
        validation_files_with_nothing_left_after_the_filters_says_so_and_succeeds,
        validation_files_max_depth_skips_deeper_entries_as_the_fork_compares_numbers,
        validation_files_json_is_every_record_pretty_printed_with_its_errors,
        validation_files_on_an_empty_index_and_a_running_rebuild_say_so,
        validation_color_listing_flags_and_environment_follow_the_fork,
        validation_a_lone_color_flag_is_no_command_and_other_commands_are_unchanged,
        validation_files_help_is_commanders_on_stdout_with_status_zero,
        validation_node_help_is_commanders_on_stdout_with_status_zero,
    ];
}
