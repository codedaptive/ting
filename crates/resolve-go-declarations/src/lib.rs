//! Go declarations for reference resolution.

mod add_go_decl;
mod go_capture;
mod go_closing;
mod go_decl;
mod go_decl_kind;
mod go_decl_value;
mod go_func_params;
mod go_keywords;
mod go_param_names;
mod go_short_decls;
mod go_signature;
mod go_var_decls;
mod go_var_spec;
mod go_window;
mod is_go_type_keyword;
mod skip_go_blanks;

pub use go_decl::GoDecl;
pub use go_decl_kind::GoDeclKind;
pub use go_decl_value::GoDeclValue;
pub use go_func_params::go_func_params;
pub use go_short_decls::go_short_decls;
pub use go_var_decls::go_var_decls;
pub use go_window::go_window;
pub use is_go_type_keyword::is_go_type_keyword;

/// An unavailable expression never matches.
pub fn matches_pattern(pattern: &Option<regex::Regex>, text: &str) -> bool {
    pattern.as_ref().is_some_and(|re| re.is_match(text))
}
