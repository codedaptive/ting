//! Go memo for reference resolution.

mod go_local_value;
mod go_memo;
mod go_memo_clear;
mod go_memo_package_clause;
mod go_qualification;
mod go_struct_members;
mod go_type_ref;
mod go_type_spec;
mod is_go_outside_import;
mod is_go_stdlib_package;
mod is_go_test_file;

pub use go_memo::GoMemo;
pub use go_qualification::GoQualification;
pub use is_go_outside_import::is_go_outside_import;
pub use go_type_ref::GoTypeRef;
pub use is_go_stdlib_package::is_go_stdlib_package;
pub use go_local_value::GoLocalValue;
pub use go_struct_members::GoStructMembers;
pub use go_type_spec::GoTypeSpec;
pub use is_go_test_file::is_go_test_file;
