//! Shared extraction helpers, the tree-sitter walker and its Rust, Swift, TypeScript, JavaScript, Dart, Lua, Luau and Python extractors, language lists and the check of which languages yield symbols, the parsed-file counts of those languages, and file records.

#[macro_use] extern crate kernel;

pub mod build_file_record;
pub mod commonjs;
pub mod cppmacro;
pub mod dart;
pub mod decode;
mod env_reads;
mod extract_cancel;
mod extract_cancel_is_set;
mod extract_cancel_new;
mod extract_cancel_set;
mod extraction_version;
mod file_level_languages;
mod yields_symbols;
mod parsed_by_language;
mod generated;
mod kernel_error;
mod kernel_languages;
mod is_js_whitespace;
pub mod javascript;
pub mod lua;
pub mod luau;
pub mod python;
pub mod rust;
pub mod swift;
pub mod typescript;
pub mod markup;
mod ts_side_languages;
pub mod tree_sitter;
pub use build_file_record::build_file_record;
pub use env_reads::reads_env;
pub use extract_cancel::ExtractCancel;
pub use extraction_version::EXTRACTION_VERSION;
pub use file_level_languages::FILE_LEVEL_LANGUAGES;
pub use yields_symbols::yields_symbols;
pub use parsed_by_language::parsed_by_language;
pub use generated::*;
pub use kernel_error::KernelError;
pub use kernel_languages::KERNEL_LANGUAGES;
pub use is_js_whitespace::is_js_whitespace;
pub use ts_side_languages::TS_SIDE_LANGUAGES;
#[cfg(test)]
mod build_file_record_tests;
#[cfg(test)]
mod extract_cancel_is_set_tests;
#[cfg(test)]
mod extract_cancel_new_tests;
#[cfg(test)]
mod extract_cancel_set_tests;
#[cfg(test)]
mod extraction_version_tests;
#[cfg(test)]
mod file_level_languages_tests;
#[cfg(test)]
mod yields_symbols_tests;
#[cfg(test)]
mod parsed_by_language_tests;
#[cfg(test)]
mod kernel_error_tests;
#[cfg(test)]
mod kernel_languages_tests;
#[cfg(test)]
mod ts_side_languages_tests;
#[cfg(test)]
mod is_js_whitespace_tests;

