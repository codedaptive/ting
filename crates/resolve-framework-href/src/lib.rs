//! Framework href for reference resolution.

mod balanced;
mod hole;
mod href_arms;
mod href_literal;
mod index_at_depth0;
mod local_search_start;
mod match_paren;
mod max_call_lines;
mod nth_argument_text;
mod parse_href_expression;
mod read_href_via_local;
mod read_string_at;
mod skip_template;
mod strip_cast_tail;
mod to_href;

pub use hole::HOLE;
pub use href_arms::href_arms;
pub use href_literal::HrefLiteral;
pub use local_search_start::local_search_start;
pub use nth_argument_text::nth_argument_text;
pub use parse_href_expression::parse_href_expression;
pub use read_href_via_local::read_href_via_local;
pub use read_string_at::read_string_at;
pub use to_href::to_href;
