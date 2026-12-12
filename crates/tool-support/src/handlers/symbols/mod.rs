//! What the symbol tools share: definitions plus lookup notes for callers/callees/impact (`find_all_symbols`),
//! definitions without lookup notes for node (`find_symbol_matches`), the answer lines and headings, and the
//! callers/callees traversal, call-site locations, list annotations and answers (`neighbour_answer_noting`, which
//! also notes the files the answer shows, and `neighbour_answer`, which keeps no such list; they read the parts,
//! `neighbour_parts`, in one state of the index: one definition's listing from
//! `single_definition_listing`, a section per definition from `neighbour_sections`, and the neighbours each prints
//! from `keep_shown`), the note a callers answer without linked callers carries about failed references of the
//! asked name (`unlinked_suffix`, `unlinked_names_note`, `unlinked_reference_sites`, `failed_reference_sites`,
//! `unlinked_callers_note`), and the note for a `file` argument that matched no definition (`file_filter_note`, its
//! bare wording `file_filter_note_text`, and both branches' bare wording `file_miss_note_text`).

mod call_site_location;
mod definition_heading;
mod edge_label;
mod failed_reference_sites;
pub mod file_filter_note;
mod file_filter_note_text;
pub mod file_miss_note_text;
pub mod find_all_symbols;
pub mod find_symbol_matches;
mod format_node_list;
mod keep_shown;
mod limit_hint;
pub mod line_suffix;
pub mod neighbour_answer;
mod neighbour_answer_noting;
mod neighbour_cut_line;
mod neighbour_nodes;
mod neighbour_parts;
mod neighbour_sections;
mod neighbour_rows;
mod neighbour_side;
mod node_list_line;
mod outside_focus_lines;
mod single_definition_listing;
mod symbol_matches;
mod unlinked_callers_note;
mod unlinked_names_note;
mod unlinked_reference_sites;
mod unlinked_suffix;
pub(crate) use call_site_location::call_site_location;
pub use definition_heading::definition_heading;
pub use edge_label::edge_label;
pub use file_filter_note::file_filter_note;
pub use file_miss_note_text::file_miss_note_text;
pub use find_all_symbols::find_all_symbols;
pub use find_symbol_matches::find_symbol_matches;
pub use format_node_list::format_node_list;
pub(crate) use keep_shown::keep_shown;
pub(crate) use limit_hint::limit_hint;
pub use line_suffix::line_suffix;
pub use neighbour_answer::neighbour_answer;
pub use neighbour_answer_noting::neighbour_answer_noting;
pub(crate) use neighbour_cut_line::neighbour_cut_line;
pub(crate) use neighbour_nodes::neighbour_nodes;
pub(crate) use neighbour_rows::NeighbourRows;
pub use neighbour_side::NeighbourSide;
pub use node_list_line::node_list_line;
pub(crate) use outside_focus_lines::outside_focus_lines;
pub use symbol_matches::SymbolMatches;
pub use unlinked_callers_note::unlinked_callers_note;
pub use unlinked_names_note::unlinked_names_note;
pub use unlinked_reference_sites::unlinked_reference_sites;
pub(crate) use unlinked_suffix::unlinked_suffix;
#[cfg(test)]
mod call_site_location_tests;
#[cfg(test)]
mod definition_heading_tests;
#[cfg(test)]
mod edge_label_tests;
#[cfg(test)]
mod failed_reference_sites_tests;
#[cfg(test)]
mod file_filter_note_tests;
#[cfg(test)]
mod file_filter_note_text_tests;
#[cfg(test)]
mod file_miss_note_text_tests;
#[cfg(test)]
mod format_node_list_tests;
#[cfg(test)]
mod keep_shown_tests;
#[cfg(test)]
mod limit_hint_tests;
#[cfg(test)]
mod line_suffix_tests;
#[cfg(test)]
mod neighbour_answer_tests;
#[cfg(test)]
mod neighbour_cut_line_tests;
#[cfg(test)]
mod neighbour_nodes_tests;
#[cfg(test)]
mod neighbour_rows_tests;
#[cfg(test)]
mod node_list_line_tests;
#[cfg(test)]
mod outside_focus_lines_tests;
#[cfg(test)]
mod unlinked_callers_note_tests;
#[cfg(test)]
mod unlinked_names_note_tests;
#[cfg(test)]
mod unlinked_reference_sites_tests;
