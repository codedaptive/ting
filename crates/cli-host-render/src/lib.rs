//! Render the text form of Xiu tool answers.

mod answer_span;
mod answer_word;
mod lookup_miss_text;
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
mod xiu_files_text;
mod xiu_state_lines;

pub use render_changed_text::render_changed_text;
pub use render_imports_text::render_imports_text;
pub use render_inline_check_text::render_inline_check_text;
pub use render_module_path_text::render_module_path_text;
pub use render_orphaned_by_text::render_orphaned_by_text;
pub use render_parse_check_text::render_parse_check_text;
pub use render_reachable_text::render_reachable_text;
pub use render_references_text::render_references_text;
pub use render_symbol_text::render_symbol_text;
pub use render_symbols_in_text::render_symbols_in_text;
