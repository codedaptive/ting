//! Pure source classification, text processing, settings and path rules.

use shared_model::Language;

/// Discovery settings specialized to Ting's language identifiers.
pub type ScanConfig = source_data::ScanConfig<Language>;

pub mod cpp;
pub mod js;
pub mod liquid;
pub mod pascal;

mod language;
pub use language::*;
mod settings;
pub use settings::*;
mod ignore;
pub use ignore::*;

mod has_git_or_index_part;
mod hash_content;
mod include_ignored_pattern_for;
mod include_static_roots;
mod index_folder_from;
mod indexed_hash_input;
mod indexed_text;
mod is_index_folder;
mod is_plain_folder_name;
mod is_valid_utf8;
mod lexical_path;
mod normalize_path;
mod oversize_stamp;
mod parse_timeout_message;
mod parse_timeout_result;
mod relative_path;
mod request_parse_budget_ms;
mod resolve_parse_budget_ms;
mod resolve_parse_timeout_ms;
mod size_exceeded_error;
mod tally_skip;
mod utf16_prefix_lossy;
pub use has_git_or_index_part::{has_git_or_index_part, skip_folder};
pub use hash_content::hash_content;
pub use include_ignored_pattern_for::include_ignored_pattern_for;
pub use include_static_roots::include_static_roots;
pub use index_folder_from::index_folder_from;
pub use indexed_hash_input::indexed_hash_input;
pub use indexed_text::indexed_text;
pub use is_index_folder::is_index_folder;
pub use is_valid_utf8::is_valid_utf8;
pub use lexical_path::lexical_path;
pub use normalize_path::normalize_path;
pub use oversize_stamp::oversize_stamp;
pub use parse_timeout_message::parse_timeout_message;
pub use parse_timeout_result::parse_timeout_result;
pub use relative_path::relative_path;
pub use request_parse_budget_ms::REQUEST_PARSE_BUDGET_MS;
pub use resolve_parse_budget_ms::resolve_parse_budget_ms;
pub use resolve_parse_timeout_ms::resolve_parse_timeout_ms;
pub use size_exceeded_error::size_exceeded_error;
pub use tally_skip::tally_skip;
pub use utf16_prefix_lossy::utf16_prefix_lossy;
mod collapse_ignored_listing;
pub use collapse_ignored_listing::collapse_ignored_listing;
mod gitlink_embedded_repo_skipped;
pub use gitlink_embedded_repo_skipped::gitlink_embedded_repo_skipped;
mod scope_ignore;
pub use scope_ignore::ScopeIgnore;
mod scope_ignore_ignores;

/// Explain a regular file absent from the scan, checking explicit exclusions first.
pub fn unlisted_reason(
    rel: &str,
    exclude: Option<&shared_files::GitignoreRules>,
    supported: impl FnOnce() -> bool,
) -> source_data::IndexAnswer {
    use source_data::IndexAnswer;
    if exclude.is_some_and(|rules| rules.ignores(rel)) {
        IndexAnswer::Excluded
    } else if supported() {
        IndexAnswer::Ignored
    } else {
        IndexAnswer::NotSource
    }
}
