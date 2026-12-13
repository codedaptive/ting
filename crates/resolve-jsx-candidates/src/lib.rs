//! Jsx candidates for reference resolution.

mod has_markup;
mod is_js_family;
mod is_jsx_child_candidate;
mod is_jsx_child_kind;
mod is_jsx_child_language;
mod is_jsx_family;
mod max_jsx_children;

pub use has_markup::has_markup;
pub use is_js_family::is_js_family;
pub use is_jsx_child_candidate::is_jsx_child_candidate;
pub use is_jsx_child_kind::is_jsx_child_kind;
pub use is_jsx_child_language::is_jsx_child_language;
pub use is_jsx_family::is_jsx_family;
pub use max_jsx_children::MAX_JSX_CHILDREN;
