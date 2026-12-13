//! Framework syntax for reference resolution.

mod extract_tail_ident;
mod framework_attempt;
mod is_truthy;
mod line_at;
mod now_millis;
mod route_node;
mod source_site;
mod utf16_width;

pub use extract_tail_ident::extract_tail_ident;
pub use framework_attempt::FrameworkAttempt;
pub use is_truthy::is_truthy;
pub use line_at::line_at;
pub use now_millis::now_millis;
pub use route_node::route_node;
pub use source_site::source_site;
pub use utf16_width::utf16_width;
