//! The `orphans` tool: the functions, methods and types a branch added since the merge base of a base ref
//! and HEAD with no callers found (fork src/extensions/queries/orphans at 4fdda779). The diff source and the store reads
//! blast already shares are tool-support's `queries_shared`. The rules read the index and the files through the
//! `OrphansStore` and `OrphansIo` traits; `store` and `io` implement them over the index's read traits, git and the
//! indexed-text search, and `handlers::orphans` serves the tool. The crate also serves Xiu's `references`,
//! `reachable`, `orphaned_by` and `inline_check`
//! (`handlers::{references, reachable, orphaned_by, inline_check}`), which read the index and the files through
//! `ProjectIo`, the same reads with no diff.

pub use tool_orphans_parse as parse;
pub use tool_orphans_report as report;
pub use tool_orphans_render as render;
pub use tool_orphans_io as io;
pub use tool_orphans_store as store;
pub use tool_orphans_freshness as freshness;
pub mod handlers {
    pub use tool_orphans_handler as orphans;
    pub use tool_orphans_inline_check as inline_check;
    pub use tool_orphans_orphaned_by as orphaned_by;
    pub use tool_orphans_reachable as reachable;
    pub use tool_orphans_references as references;
}
pub mod orphans {
    pub use tool_orphans_orphaned_by::orphaned_by;
    pub use tool_orphans_reachable::reach;
    pub use tool_orphans_references::references;
    pub use tool_orphans_run::base_required;
    pub use tool_orphans_find::CANDIDATE_KINDS;
    pub use tool_orphans_model::CERTAIN_NAME_MATCH;
    pub use tool_orphans_mentions::contains_word;
    pub use tool_orphans_rules::external_requirements;
    pub use tool_orphans_model::FailedRef;
    pub use tool_orphans_find::find_orphans;
    pub use tool_orphans_rules::has_attribute;
    pub use tool_orphans_model::IncomingUse;
    pub use tool_orphans_model::is_guess;
    pub use tool_orphans_model::language_key;
    pub use tool_orphans_rules::last_segment;
    pub use tool_orphans_model::LOW_CONFIDENCE;
    pub use tool_orphans_mentions::mention_batches;
    pub use tool_orphans_mentions::mention_pattern;
    pub use tool_orphans_mentions::mention_pattern_bytes;
    pub use tool_orphans_mentions::MENTION_PATTERN_BYTES;
    pub use tool_orphans_mentions::MENTION_SEARCH_CAP;
    pub use tool_orphans_model::NodeDetail;
    pub use tool_orphans_model::OrphanNode;
    pub use tool_orphans_run::OrphansAnswer;
    pub use tool_orphans_model::OrphansError;
    pub use tool_orphans_model::OrphansIo;
    pub use tool_orphans_model::OrphansStore;
    pub use tool_orphans_mentions::ref_rank;
    pub use tool_orphans_run::run_orphans;
    pub use tool_orphans_model::SearchHits;
    pub use tool_orphans_model::TextHit;
}
