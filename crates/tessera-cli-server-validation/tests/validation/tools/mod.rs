//! The tools lane's validation tests (rule 11): each runs a real binary or process, or times a traversal, so none
//! belongs in the tools integration target. `copybook_rits` checks explore over COBOL copybooks, and its CLI case runs
//! the shipped ccting binary.
//! `tool_fresh_served` drives a `fresh: true` call through the real builder of a served session, run out of process
//! by its fixture `served_session` (macOS and Linux only). `search_fts5_oracle` checks search's FTS5 port, and
//! `search_rank_oracle` the FTS and LIKE candidates of `search_nodes`, against a real FTS5 table run through the
//! outside `sqlite3` binary (`fts5_oracle_sqlite3`, `fts5_oracle_table`, `fts5_oracle_corpus`; Unix only).
//! `store_timing` times a callers traversal over a few thousand nodes. The fixtures they share with tests/tools are
//! kept local to this package.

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

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod blast_repo;
mod index;
mod index_path;
mod indexed_repo;
mod project;
#[cfg(unix)]
mod search_index;
mod tool_explore_calls;

#[cfg(unix)]
#[test]
fn sqlite_search_oracles() {
    check_cases![
        search_rank_oracle::rit_fts_candidates_are_fts5s_rows_in_its_order_with_its_scores,
        search_rank_oracle::like_candidates_are_sqlites_like_rows_in_its_order,
        search_fts5_oracle::oracle_has_fts5,
        search_fts5_oracle::code_points_tokenize_as_fts5_does,
        search_fts5_oracle::random_corpus_token_streams_match_fts5,
        search_fts5_oracle::random_queries_match_the_same_rows_with_the_same_bm25,
        search_fts5_oracle::r4_a_term_without_tokens_matches_nothing_and_raises_no_error,
    ];
}
