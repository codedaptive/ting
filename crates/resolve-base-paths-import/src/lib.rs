//! Import specifiers to files (fork `import-resolver.ts`: `resolveImportPath` and what it calls), for the ES-module
//! family, C and C++: relative specifiers, aliases (`paths`, `baseUrl`), workspace packages, emitted extensions (`./x.js`
//! for `x.ts`), index files, build output read as the source it is built from, and the C/C++ include directories.
//! Python module specifiers (`pkg.mod`, `..sibling`) resolve on their own path, `resolve_python_module`, over a
//! `PythonModuleIndex` of the indexed `.py` files and the roots modules are found from; `python_dotted_name` goes the
//! other way, from a `.py` file to its dotted name. A Lua or Luau `require`
//! resolves on its own path too, `lua_require_file`, by module-path suffix over the project's files.

mod built_source_of;
mod c_cpp_stdlib_headers;
mod built_sources_of;
mod declared_workspace_entry;
mod extensions_for;
mod find_source_for_emitted;
mod indexed_spelling;
mod indexed_target;
mod is_esm_language;
mod is_external_import;
mod lua_require_file;
mod own_config_candidates;
mod resolve_aliased_import;
mod resolve_cpp_include_path;
mod resolve_from_own_config;
mod resolve_import_path;
mod resolve_relative_import;
mod try_with_extensions;
pub use is_esm_language::is_esm_language;
pub use is_external_import::is_external_import;
pub use lua_require_file::lua_require_file;
pub use resolve_import_path::resolve_import_path;

pub use resolve_base_modules::*;
