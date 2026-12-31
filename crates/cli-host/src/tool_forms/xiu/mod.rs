//! `<program> symbol`, `<program> symbols-in`, `<program> changed`, `<program> references`, `<program> reachable`,
//! `<program> orphaned-by`, `<program> module-path`, `<program> imports`, `<program> inline-check` and
//! `<program> parse-check`: the CLI forms of the Xiu tools `symbol`, `symbols_in`,
//! `changed`, `references`, `reachable`, `orphaned_by`,
//! `module_path`, `imports`, `inline_check` and `parse_check`, each a
//! `XiuForm`. `xiu_command` runs all but `parse-check`; `parse_check_command` runs its own, as it also reads stdin.

mod answer_span;
mod answer_word;
mod changed_command;
mod imports_command;
mod inline_check_command;
mod lookup_miss_text;
mod merge_stale_files;
mod module_path_command;
mod orphaned_by_command;
mod parse_check_command;
mod parse_xiu_cli_args;
mod reachable_command;
mod references_command;
mod render_changed_text;
mod render_imports_text;
mod render_inline_check_text;
mod render_module_path_text;
mod render_orphaned_by_text;
mod render_parse_check_text;
mod render_reachable_text;
mod render_references_text;
mod render_symbol_text;
mod render_symbols_in_text;
mod symbol_command;
mod symbols_in_command;
mod write_xiu_answer;
mod xiu_cli_args;
mod xiu_command;
mod xiu_files_text;
mod xiu_form;
mod xiu_help;
pub use changed_command::changed_command;
pub use imports_command::imports_command;
pub use inline_check_command::inline_check_command;
pub use module_path_command::module_path_command;
pub use orphaned_by_command::orphaned_by_command;
pub use parse_check_command::parse_check_command;
pub use reachable_command::reachable_command;
pub use references_command::references_command;
pub use symbol_command::symbol_command;
pub use symbols_in_command::symbols_in_command;
#[cfg(test)]
mod answer_span_tests;
#[cfg(test)]
mod answer_word_tests;
#[cfg(test)]
mod changed_command_tests;
#[cfg(test)]
mod imports_command_tests;
#[cfg(test)]
mod inline_check_command_tests;
#[cfg(test)]
mod lookup_miss_text_tests;
#[cfg(test)]
mod merge_stale_files_tests;
#[cfg(test)]
mod module_path_command_tests;
#[cfg(test)]
mod orphaned_by_command_tests;
#[cfg(test)]
mod parse_check_command_tests;
#[cfg(test)]
mod parse_xiu_cli_args_tests;
#[cfg(test)]
mod reachable_command_tests;
#[cfg(test)]
mod references_command_tests;
#[cfg(test)]
mod render_changed_text_tests;
#[cfg(test)]
mod render_imports_text_tests;
#[cfg(test)]
mod render_inline_check_text_tests;
#[cfg(test)]
mod render_module_path_text_tests;
#[cfg(test)]
mod render_orphaned_by_text_tests;
#[cfg(test)]
mod render_parse_check_text_tests;
#[cfg(test)]
mod render_reachable_text_tests;
#[cfg(test)]
mod render_references_text_tests;
#[cfg(test)]
mod render_symbol_text_tests;
#[cfg(test)]
mod render_symbols_in_text_tests;
#[cfg(test)]
mod symbol_command_tests;
#[cfg(test)]
mod symbols_in_command_tests;
#[cfg(test)]
mod write_xiu_answer_tests;
#[cfg(test)]
mod xiu_files_text_tests;
#[cfg(test)]
mod xiu_help_tests;
