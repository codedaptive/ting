//! How source files are named, classified and matched against ignore rules.

mod gitignore_rules;
mod gitignore_rules_ancestor_ignored;
mod gitignore_rules_from_lines;
mod gitignore_rules_ignores;
mod gitignore_rules_unignores;
mod go_package_clause;
pub mod is_declaration_file;
pub mod is_generated_file;
pub mod is_minified_content;
pub mod is_test_file;
pub mod is_test_path;
pub mod posix_basename;
pub use posix_basename::posix_basename;
pub use gitignore_rules::GitignoreRules;
pub use go_package_clause::go_package_clause;
pub use is_declaration_file::is_declaration_file;
pub use is_generated_file::is_generated_file;
pub use is_minified_content::is_minified_content;
pub use is_test_file::is_test_file;
pub use is_test_path::is_test_path;
mod useful_file;
pub use useful_file::useful_file;
