//! The default exclusions and the ignore rules that apply at a repository root.

mod build_default_ignore;
mod build_default_ignore_with;
mod build_output_folder_under_src;
mod default_ignore;
mod default_ignore_ignores;
mod default_ignore_patterns;
mod defaults_only_ignore;
mod jvm_build_package_dirs;
mod optional_rules;
mod read_git_exclude_extra_patterns;
mod read_gitignore_patterns;
mod read_rule_file_patterns;

pub use build_default_ignore::build_default_ignore;
pub use build_default_ignore_with::build_default_ignore_with;
pub use default_ignore::DefaultIgnore;
pub use defaults_only_ignore::defaults_only_ignore;
pub use optional_rules::optional_rules;
pub use read_gitignore_patterns::read_gitignore_patterns;
