//! Jsx files for reference resolution.

mod export_memo;
mod imported_tag_modules;
mod imports_of;
mod jsx_file;
mod jsx_file_export_of;
mod jsx_file_imports;
mod jsx_file_mappings;
mod jsx_file_new;
mod jsx_file_own_value;
mod language_for_jsx_file;
mod project_import;

pub use imported_tag_modules::imported_tag_modules;
pub use imports_of::ImportsOf;
pub use jsx_file::JsxFile;
pub use language_for_jsx_file::language_for_jsx_file;
pub use project_import::project_import;
