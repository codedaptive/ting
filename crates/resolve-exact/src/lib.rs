//! Exact for reference resolution.

mod is_fuzzy_survivor;
mod is_import_shadowed_by_js_binding;
mod match_by_exact_name;
mod match_fuzzy;

pub use match_fuzzy::match_fuzzy;
pub use is_import_shadowed_by_js_binding::is_import_shadowed_by_js_binding;
pub use match_by_exact_name::match_by_exact_name;
