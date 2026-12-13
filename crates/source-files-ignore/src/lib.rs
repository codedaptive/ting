//! Read project ignore rules and combine them with the defaults.

mod build_default_ignore;
mod build_default_ignore_with;
mod read_git_exclude_extra_patterns;
mod read_gitignore_patterns;
mod read_rule_file_patterns;

pub use build_default_ignore::build_default_ignore;
pub use build_default_ignore_with::build_default_ignore_with;
pub use read_gitignore_patterns::read_gitignore_patterns;
