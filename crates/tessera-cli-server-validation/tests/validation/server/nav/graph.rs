//! `callers`, `callees` and `impact` end to end through the binary (fork `codegraph.ts` at 4fdda779:2578-2865;
//! `cli-definition-grouping.test.ts`, `cli-truncation.test.ts`, `cli-no-color.test.ts`), and every numeric
//! flag value gives the fork's answer. Node ids and edges come from the owners (`lookup`, `GraphTraverser`) for the
//! same index; the text around them is the fork's, written out, except the unlinked-callers note of the `callers`
//! text answer, which is the MCP callers answer's, the empty-answer lines of `callers` and `callees` (rule 47) and the
//! edge-confidence line in the `impact` help (rule 51). SPEC-ting-server rules 45, 49 and 53 add lines and fields to
//! the `callers` and `impact` answers and change no entry: each answer is checked to carry them in their shape
//! (`end_block`, `fork_json`), and the rest is compared with the fork's.

mod grouping;
use grouping::*;
mod sample_projects;
use sample_projects::*;
mod running;
use running::*;
mod end_block;
use end_block::*;
mod json_fields;
use json_fields::*;
mod owner;
use owner::*;
mod definitions;
use definitions::*;
mod overloads;
use overloads::*;
mod unions;
use unions::*;
mod truncation;
use truncation::*;
mod exact_answers;
use exact_answers::*;
mod numbers;
use numbers::*;
mod arguments;
use arguments::*;

use super::support::{ccting, Outcome, Project};
use crate::process_slot::process_slot;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::rc::Rc;
use ::cli_support_terminal::UNICODE_GLYPHS as G;
use ::shared::test_support::TempDir;
use ::shared_model::{Edge, Node};
use ::shared::PROGRAM_NAME;
use ::store_location::database_path;
use ::store_handle::Store;
use ::graph_lookup::SymbolLookupHost;
use ::graph_traversal::{CallSiteDirection, GraphTraverser};
use ::tool_support_project::IndexedProject;

const COMMANDS: [&str; 3] = ["callers", "callees", "impact"];

fn result_key(command: &str) -> &str {
    if command == "impact" { "affected" } else { command }
}

fn array(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap_or_else(|| panic!("not an array: {v}"))
}

fn names(v: &Value) -> Vec<&str> {
    array(v).iter().map(|n| n["name"].as_str().unwrap()).collect()
}

#[test]
fn definition_groups_and_file_selection() {
    let _slot = process_slot(false);
    let _fixtures = super::support::Fixtures;
    check_cases![
        validation_json_attributes_every_result_and_edge_to_its_own_definition,
        validation_text_prints_each_definition_above_only_its_own_results,
        validation_file_narrows_to_one_definition_with_or_without_a_leading_dot_slash,
        validation_a_file_matching_no_definition_shows_all_with_the_note_in_json_and_as_a_warning,
        validation_without_a_file_the_json_omits_file_and_note,
        validation_same_file_overloads_stay_one_definition,
        validation_an_unknown_qualified_name_is_not_found_and_never_another_definition,
        validation_different_qualified_names_in_one_file_are_separate_definitions,
        validation_callers_json_unions_call_sites_and_recursion_across_definitions,
        validation_a_shared_neighbour_is_in_each_definition_and_once_in_the_union,
        validation_the_limit_applies_to_each_definition_and_the_union_independently,
        validation_impact_depth_applies_within_each_definition_with_its_own_counts,
        validation_an_ambiguous_text_answer_with_a_negative_limit_shows_the_forks_counts,
        validation_definitions_beyond_the_search_cap_are_all_listed_and_each_can_be_narrowed_to,
    ];
}

#[test]
fn graph_text_json_and_call_sites() {
    let _slot = process_slot(false);
    let _fixtures = super::support::Fixtures;
    check_cases![
        validation_callers_text_reports_unlinked_references,
        validation_callers_truncation_is_reported_in_json_and_text,
        validation_callees_truncation_is_reported_in_json_and_text,
        validation_callers_text_lists_each_site_caps_and_marks_recursion,
        validation_callees_text_uses_declaration_line_not_call_sites,
        validation_call_site_json_lists_uncapped_lines_recursion_and_definition_edges,
        validation_callers_json_is_the_forks_object_key_for_key,
        validation_color_callers_flags_and_environment_follow_the_fork,
        validation_impact_json_and_text_are_the_forks,
    ];
}

#[test]
fn graph_arguments_limits_and_depth() {
    let _slot = process_slot(false);
    let _fixtures = super::support::Fixtures;
    check_cases![
        validation_a_zero_or_negative_limit_slices_as_javascript_does,
        validation_a_nan_limit_lists_nothing_prints_null_and_is_not_truncated,
        validation_an_empty_limit_is_the_default_and_parse_int_reads_a_leading_integer,
        validation_an_overflowing_limit_is_infinity_listed_in_full_and_printed_as_null,
        validation_a_huge_finite_limit_prints_javascripts_digits,
        validation_impact_depth_is_clamped_to_one_through_ten,
        validation_a_nan_impact_depth_walks_the_default_depth_of_two,
        validation_each_command_needs_its_symbol_and_an_index,
        validation_a_short_value_flag_takes_the_rest_of_its_token,
        validation_boolean_short_flags_combine_with_a_value_flag_last,
        validation_a_negative_number_is_the_symbol_not_an_option,
        validation_graph_help_is_commanders_on_stdout_with_status_zero_and_no_symbol_or_index_needed,
        validation_help_after_a_double_dash_or_as_a_value_is_not_help,
    ];
}
