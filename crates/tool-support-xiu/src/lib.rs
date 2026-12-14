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
pub mod candidates_json;
pub mod file_stale;
pub mod files_json;
pub mod id_file;
pub mod indexes_path;
pub mod lookup_target;
pub mod not_found;
pub mod root_relative;
pub mod source_file;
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
pub use candidates_json::candidates_json;
pub use file_stale::file_stale;
pub use files_json::files_json;
pub use id_file::id_file;
pub use indexes_path::indexes_path;
pub use indexes_path::NOT_INDEXED;
pub use lookup_target::lookup_target;
pub use not_found::not_found;
pub use root_relative::root_relative;
pub use symbol_answer::SymbolAnswer;
pub use symbol_answer_of::symbol_answer_of;
pub use symbol_id::SymbolId;
pub use symbol_lookup::symbol_lookup;
pub use symbols_in_answer::SymbolsInAnswer;
