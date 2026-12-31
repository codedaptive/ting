//! Xiu's A3 `parse_check`: whether the given text of a file parses with the grammar Ting indexes it
//! with, and each error's position (server spec rule 37). It probes for an initialized index to pick the
//! project root and reads that root's ccting.json, but answers from no index and writes no file of its own.

mod handle_parse_check;
mod parse_check_definition;
mod parse_check_json;
mod parse_check_tool;
mod parse_check_tool_call;
pub use handle_parse_check::handle_parse_check;
pub use parse_check_definition::parse_check_definition;
pub use parse_check_json::parse_check_json;
pub use parse_check_tool::ParseCheckTool;
#[cfg(test)]
mod handle_parse_check_tests;
#[cfg(test)]
mod parse_check_definition_tests;
#[cfg(test)]
mod parse_check_json_tests;
