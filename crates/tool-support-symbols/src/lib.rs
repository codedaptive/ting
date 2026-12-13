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
mod format_node_list;
mod keep_shown;
pub mod line_suffix;
pub mod neighbour_answer;
mod neighbour_answer_noting;
mod neighbour_nodes;
mod neighbour_parts;
mod neighbour_rows;
mod neighbour_sections;
mod neighbour_side;
mod node_list_line;
mod outside_focus_lines;
mod single_definition_listing;
mod unlinked_suffix;

use call_site_location::call_site_location;
pub use definition_heading::definition_heading;
pub use edge_label::edge_label;
pub use format_node_list::format_node_list;
use keep_shown::keep_shown;
pub use line_suffix::line_suffix;
pub use neighbour_answer::neighbour_answer;
pub use neighbour_answer_noting::neighbour_answer_noting;
use neighbour_nodes::neighbour_nodes;
use neighbour_rows::NeighbourRows;
pub use neighbour_side::NeighbourSide;
pub use node_list_line::node_list_line;
use outside_focus_lines::outside_focus_lines;
use unlinked_suffix::unlinked_suffix;
