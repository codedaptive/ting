//! The tools lane's validation tests (rule 11): each runs a real binary or process, or times a traversal, so none
//! belongs in the tools integration target. `copybook_rits` checks explore over COBOL copybooks, and its CLI case runs
//! the shipped ccting binary.
//! `tool_fresh_served` drives a `fresh: true` call through the real builder of a served session, run out of process
//! by its fixture `served_session` (macOS and Linux only). `search_fts5_oracle` checks search's FTS5 port, and
//! `search_rank_oracle` the FTS and LIKE candidates of `search_nodes`, against a real FTS5 table run through the
//! outside `sqlite3` binary (`fts5_oracle_sqlite3`, `fts5_oracle_table`, `fts5_oracle_corpus`; Unix only).
//! `store_timing` times a callers traversal over a few thousand nodes. The fixtures they share with tests/tools are
//! included from there by path.

mod copybook_rits;
#[cfg(unix)]
mod fts5_oracle_corpus;
#[cfg(unix)]
mod fts5_oracle_sqlite3;
#[cfg(unix)]
mod fts5_oracle_table;
#[cfg(unix)]
mod search_fts5_oracle;
#[cfg(unix)]
mod search_rank_oracle;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod served_session;
mod store_timing;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod tool_fresh_served;

#[allow(dead_code)]
#[path = "../../tools/blast_repo.rs"]
mod blast_repo;
#[allow(dead_code)]
#[path = "../../tools/index.rs"]
mod index;
#[allow(dead_code)]
#[path = "../../tools/index_path.rs"]
mod index_path;
#[allow(dead_code)]
#[path = "../../tools/indexed_repo.rs"]
mod indexed_repo;
#[allow(dead_code)]
#[path = "../../tools/project.rs"]
mod project;
#[allow(dead_code)]
#[path = "../../tools/search_index.rs"]
mod search_index;
#[allow(dead_code)]
#[path = "../../tools/tool_explore_calls.rs"]
mod tool_explore_calls;
