//! Decode text and keep a bounded set of matching lines in display order.

mod capped_hits;
mod capped_hits_add;
mod capped_hits_compare;
mod capped_hits_kept;
mod capped_hits_new;
mod capped_hits_peak;
mod grep_error;
mod grep_error_fmt;
mod has_newline_literal;
mod hit_text;
mod line_hits;
mod line_regex;
mod match_column;
mod raw_hit;
mod text_bytes;

pub use capped_hits::CappedHits;
pub use grep_error::GrepError;
use hit_text::hit_text;
pub use line_hits::line_hits;
pub use line_regex::line_regex;
use match_column::match_column;
pub use raw_hit::RawHit;
pub use text_bytes::text_bytes;
