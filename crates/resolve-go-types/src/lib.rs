//! Go types for reference resolution.

mod go_alias_target;
mod go_decl_lines;
mod go_declared_type_package;
mod go_embedded_types;
mod go_has_no_project_methods;
mod go_method_on_type;
mod go_named_type_decls;
mod go_type_text;
mod go_unread_file_declares;
mod go_unread_file_methods;
mod go_unread_package_files;
mod go_written_type;
mod is_go_builtin_field_type;
mod is_go_outside_package;
mod is_go_outside_type;

pub use go_alias_target::go_alias_target;
pub use go_declared_type_package::go_declared_type_package;
pub use go_has_no_project_methods::go_has_no_project_methods;
pub use go_method_on_type::go_method_on_type;
pub use go_named_type_decls::go_named_type_decls;
pub use go_type_text::GoTypeText;
pub use go_unread_file_declares::go_unread_file_declares;
pub use go_written_type::go_written_type;
pub use is_go_builtin_field_type::is_go_builtin_field_type;
pub use is_go_outside_package::is_go_outside_package;
pub use is_go_outside_type::is_go_outside_type;
