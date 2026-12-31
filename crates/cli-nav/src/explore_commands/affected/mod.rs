//! `affected`: the test files reached through the code graph from changed files, with the answer's completeness and
//! index state, answered in the machine server.

mod affected_asks_for_json;
#[cfg(test)]
mod affected_asks_for_json_tests;
mod affected_cli_command;
mod affected_command;
mod affected_completeness;
mod affected_filter_matcher;
mod affected_report;
mod affected_walk;
mod collect_affected_tests;
mod inbound_file_edges;
mod normalize_index_path;
mod parse_affected_command;
mod print_affected;
pub use affected_cli_command::AffectedCliCommand;
pub use affected_command::affected_command;
#[cfg(test)]
mod affected_cli_command_tests;
#[cfg(test)]
mod affected_command_tests;
#[cfg(test)]
mod affected_completeness_tests;
#[cfg(test)]
mod affected_filter_matcher_tests;
#[cfg(test)]
mod affected_report_tests;
#[cfg(test)]
mod collect_affected_tests_tests;
#[cfg(test)]
mod inbound_file_edges_tests;
#[cfg(test)]
mod normalize_index_path_tests;
#[cfg(test)]
mod print_affected_tests;
