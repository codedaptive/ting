//! Shared helpers for Xiu's answers: the hash of a file's bytes as read from disk, whether it is stale against its
//! index record (`is_stale`, and `file_stale` against the record the index holds now), the one bounded sync that
//! catches a stale file up (`catch_up`), whether the folder's checked-out revision has moved since the index recorded
//! one (`revision_moved`, asked of the folder's working copy through the program's `Vcs` by `folder_revision_moved`,
//! its `RevisionMove`) and which used files differ since the recorded revision (`moved_files`, asked the same way by
//! `folder_moved_files`), the byte span of a stored line and column range in raw disk bytes, the
//! symbol id, and the answers' shapes and JSON. It also holds the symbol lookup the answers share: a query read as an
//! id (`id_file`, with `root_relative`), the nodes it names (`symbol_lookup`), whether a catch-up may change the
//! answer (`behind`), one node as an answer (`symbol_answer_of`), the miss (`not_found`), the not-indexed
//! predicate with its words (`indexes_path`, `NOT_INDEXED`) and one matched node read from disk as an answer
//! (`answer_of`); and for Part B (server spec rule 57) the one symbol an argument names (`lookup_target`) and the
//! answers' `files` array (`files_json`). The A1 and A2 tools that use them are tool-symbol's
//! `handlers::xiu_symbol`, the B1-B3 tools are tool-orphans' `handlers::{references, reachable, orphaned_by}`, and
//! C1 and C2 (tool-parse-check's `answer_module_path` and `answer_imports`) use `files_json` too;
//! tool-node's `is_file_stale_on_disk` and tool-explore's `explore_parts` and `read_explore_file` use `is_stale`
//! through `completeness::stale_files`. `catch_up` is used by tool-symbol, tool-explore's
//! `explore_parts`, tool-node, `lookup_target`, `read_caught_up` and `read_moved_caught_up`; `folder_revision_moved` is used by
//! `explore_parts` and `read_one_state_moved`, and `folder_moved_files` by `stale_with_moved` (which `explore_parts` and
//! `read_one_state_moved` call).

pub mod answer_of;
pub mod behind;
pub mod byte_range;
pub mod bytes_hash;
pub mod candidates_json;
pub mod catch_up;
pub mod file_stale;
pub mod files_json;
pub mod folder_moved_files;
pub mod folder_revision_moved;
pub mod id_file;
pub mod indexes_path;
pub mod is_stale;
pub mod lookup_target;
pub mod marked_stale;
pub mod moved_files;
pub mod not_found;
pub mod revision_move;
pub mod revision_moved;
pub mod root_relative;
pub mod symbol_answer;
pub mod symbol_answer_of;
mod symbol_answer_to_json;
pub mod symbol_id;
mod symbol_id_display;
mod symbol_id_parse;
pub mod symbol_lookup;
pub mod symbols_in_answer;
mod symbols_in_answer_to_json;
pub use answer_of::answer_of;
pub use behind::behind;
pub use byte_range::byte_range;
pub use bytes_hash::bytes_hash;
pub use candidates_json::candidates_json;
pub use catch_up::catch_up;
pub use file_stale::file_stale;
pub use files_json::files_json;
pub use folder_moved_files::folder_moved_files;
pub use folder_revision_moved::folder_revision_moved;
pub use id_file::id_file;
pub use indexes_path::{indexes_path, NOT_INDEXED};
pub use is_stale::is_stale;
pub use lookup_target::lookup_target;
pub use marked_stale::marked_stale;
pub use moved_files::moved_files;
pub use not_found::not_found;
pub use revision_move::RevisionMove;
pub use revision_moved::revision_moved;
pub use root_relative::root_relative;
pub use symbol_answer::SymbolAnswer;
pub use symbol_answer_of::symbol_answer_of;
pub use symbol_id::SymbolId;
pub use symbol_lookup::symbol_lookup;
pub use symbols_in_answer::SymbolsInAnswer;
#[cfg(test)]
mod byte_range_tests;
#[cfg(test)]
mod bytes_hash_tests;
#[cfg(test)]
mod candidates_json_tests;
#[cfg(test)]
mod catch_up_tests;
#[cfg(test)]
mod marked_stale_tests;
#[cfg(test)]
mod moved_files_tests;
#[cfg(test)]
mod not_found_tests;
#[cfg(test)]
mod revision_moved_tests;
#[cfg(test)]
mod root_relative_tests;
#[cfg(test)]
mod symbol_answer_of_tests;
#[cfg(test)]
mod symbol_answer_to_json_tests;
#[cfg(test)]
mod symbol_id_display_tests;
#[cfg(test)]
mod symbol_id_parse_tests;
#[cfg(test)]
mod symbols_in_answer_to_json_tests;
