//! JavaScript whitespace and UTF-16 lengths shared by search and explore.

pub mod is_js_whitespace;
pub mod js_length;
pub use is_js_whitespace::is_js_whitespace;
pub use js_length::js_length;
