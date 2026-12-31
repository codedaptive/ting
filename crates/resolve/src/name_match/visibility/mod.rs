//! Whether a reference can name a declaration: by its lexical scope (fork `isLexicallyReachable`), and from another
//! file at all (fork `isVisibleAcrossFiles`).

mod is_go_name_visible;
#[cfg(test)]
mod is_go_name_visible_tests;
mod is_lexically_reachable;
mod is_minified_script;
mod is_test_suite_path;
mod is_visible_across_files;
mod is_visible_across_files_with_rust;
mod is_visible_target_with_rust;
mod is_visible_target_with_rust_checked;
#[cfg(test)]
mod is_visible_target_with_rust_tests;
#[cfg(test)]
mod is_visible_target_with_rust_checked_tests;
mod lexical_scope_of;
mod local_declaration_scope;
mod private_is_file_local;
mod rust_memo_is_visible_target;
#[cfg(test)]
mod rust_memo_is_visible_target_tests;
pub(crate) use is_go_name_visible::is_go_name_visible;
pub(crate) use is_lexically_reachable::is_lexically_reachable;
pub(crate) use is_test_suite_path::is_test_suite_path;
pub(crate) use is_visible_across_files::is_visible_across_files;
pub(crate) use is_visible_across_files_with_rust::is_visible_across_files_with_rust;
#[cfg(test)]
mod is_lexically_reachable_tests;
#[cfg(test)]
mod is_minified_script_tests;
#[cfg(test)]
mod is_test_suite_path_tests;
#[cfg(test)]
mod is_visible_across_files_rust_tests;
#[cfg(test)]
mod is_visible_across_files_tests;
#[cfg(test)]
mod is_visible_across_files_with_rust_tests;
#[cfg(test)]
mod lexical_scope_of_tests;
#[cfg(test)]
mod local_declaration_scope_tests;
