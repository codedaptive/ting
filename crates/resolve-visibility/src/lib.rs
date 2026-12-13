//! Visibility for reference resolution.

mod gate_language_match;
mod is_go_name_visible;
mod is_lexically_reachable;
mod is_minified_script;
mod is_test_suite_path;
mod lexical_scope_of;
mod local_declaration_scope;
mod private_is_file_local;

pub use gate_language_match::gate_language_match;
pub use is_go_name_visible::is_go_name_visible;
pub use is_lexically_reachable::is_lexically_reachable;
pub use is_minified_script::is_minified_script;
pub use is_test_suite_path::is_test_suite_path;
pub use private_is_file_local::private_is_file_local;
mod is_visible_across_files;
pub use is_visible_across_files::is_visible_across_files;
mod is_visible_target_with_rust;
pub use is_visible_target_with_rust::is_visible_target_with_rust;
mod is_c_source_file;
pub use is_c_source_file::is_c_source_file;
mod is_objc_file_local_elsewhere;
pub use is_objc_file_local_elsewhere::is_objc_file_local_elsewhere;
mod framework_result;
pub use framework_result::framework_result;
mod is_name_pick_eligible;
pub use is_name_pick_eligible::is_name_pick_eligible;
mod pick_by_name_and_kind;
pub use pick_by_name_and_kind::pick_by_name_and_kind;
