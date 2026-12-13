//! Scoring: the fork's query-utils.ts and the rescoring arithmetic of `searchNodes` (queries.ts:1886-1904), so the
//! ranking step only plugs them in. `search_score` is one candidate's final score; the rest are its terms and the
//! helpers explore shares (`extract_search_terms`, `is_distinctive_identifier`, ...).

mod deprioritized_name_bonus_scale;
pub mod derive_project_name_tokens;
pub mod extract_search_terms;
pub mod is_distinctive_identifier;
mod is_stop_word;
mod kind_bonus;
pub mod name_match_bonus;
pub mod normalize_name_token;
mod path_relevance_query;
mod posix_dirname;
mod score_path_relevance;
mod search_score;
mod split_camel_humps;
pub mod stem_variants;
pub use deprioritized_name_bonus_scale::DEPRIORITIZED_NAME_BONUS_SCALE;
pub use derive_project_name_tokens::derive_project_name_tokens;
pub use extract_search_terms::extract_search_terms;
pub use is_distinctive_identifier::is_distinctive_identifier;
pub use is_stop_word::is_stop_word;
pub use kind_bonus::kind_bonus;
pub use name_match_bonus::name_match_bonus;
pub use normalize_name_token::normalize_name_token;
pub use path_relevance_query::PathRelevanceQuery;
pub use score_path_relevance::score_path_relevance;
pub use search_score::search_score;
pub use stem_variants::stem_variants;
