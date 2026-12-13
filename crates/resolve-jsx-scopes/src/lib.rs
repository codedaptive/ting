//! Jsx scopes for reference resolution.

mod binding_element_at;
mod binds_pattern;
mod declared_inside;
mod destructures;
mod enclosing_opener;
mod functions_around;
mod jsx_tags;
mod key_opens_element;
mod line_end;
mod matching_closer;
mod opens_parameters;
mod own_lines_bind;
mod pattern_reach;
mod patterns_bind;
mod span_tags;
mod span_tags_destructured_by;
mod span_tags_new;
mod top_level_patterns;
mod word_ending_at;

pub use declared_inside::declared_inside;
pub use functions_around::functions_around;
pub use jsx_tags::jsx_tags;
pub use own_lines_bind::own_lines_bind;
pub use patterns_bind::patterns_bind;
pub use span_tags::SpanTags;
pub use top_level_patterns::top_level_patterns;
