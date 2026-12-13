//! Render a blast report as text, Markdown or JSON.

mod area_json;
mod caveat_lines;
mod changed_file_json;
mod detail_sections;
mod headline;
mod impact_table;
mod impacted_json;
mod json_report;
mod markdown_report;
mod module_json;
mod node_json;
mod plural;
mod symbol_list;
mod test_glyph;
mod test_headline;
mod test_signal_section;
mod test_suite_section;
mod text_modules;
mod text_report;
pub use json_report::json_report;
pub use markdown_report::markdown_report;
pub use text_report::text_report;
