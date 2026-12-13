//! Go packages for reference resolution.

mod find_go_module_for_import;
mod go_dir_of;
mod go_dot_imports;
mod go_file_imports;
mod go_import;
mod go_import_package_dir;
mod go_module;
mod go_module_package_dir;
mod go_package_dir;
mod go_package_types;
mod go_packages;
mod go_packages_bare_type_dir;
mod go_packages_dot_imports;
mod go_packages_imports;
mod go_packages_lines;
mod go_packages_modules;
mod go_packages_package_dir;
mod is_go_ident;
mod is_go_type_kind;

pub use go_dot_imports::GoDotImports;
pub use go_import::GoImport;
pub use go_import_package_dir::go_import_package_dir;
pub use go_module::GoModule;
pub use go_package_dir::go_package_dir;
pub use go_package_types::go_package_types;
pub use go_packages::GoPackages;
pub use is_go_ident::is_go_ident;
pub use is_go_ident::is_go_ident_byte;
pub use is_go_type_kind::is_go_type_kind;
