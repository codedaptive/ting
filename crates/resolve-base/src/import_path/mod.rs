//! Import specifiers to files (fork `import-resolver.ts`: `resolveImportPath` and what it calls), for the ES-module
//! family, C and C++: relative specifiers, aliases (`paths`, `baseUrl`), workspace packages, emitted extensions (`./x.js`
//! for `x.ts`), index files, build output read as the source it is built from, and the C/C++ include directories.
//! Python module specifiers (`pkg.mod`, `..sibling`) resolve on their own path, `resolve_python_module`, over a
//! `PythonModuleIndex` of the indexed `.py` files and the roots modules are found from; `python_dotted_name` goes the
//! other way, from a `.py` file to its dotted name. A Lua or Luau `require`
//! resolves on its own path too, `lua_require_file`, by module-path suffix over the project's files.

mod build_python_module_index;
mod built_source_of;
mod c_cpp_stdlib_headers;
mod built_sources_of;
mod declared_python_roots;
mod declared_root_dir;
mod declared_workspace_entry;
mod extensions_for;
mod find_source_for_emitted;
mod indexed_spelling;
mod indexed_target;
mod ini_tables;
mod is_esm_language;
mod is_external_import;
mod is_python_external_head;
mod is_within_dir;
mod lua_require_file;
mod own_config_candidates;
mod pytest_python_paths;
mod python_module_at;
mod python_module_index;
mod python_module_under;
mod python_dotted_name;
mod python_root_heads;
mod resolve_aliased_import;
mod resolve_cpp_include_path;
mod resolve_from_own_config;
mod resolve_import_path;
mod resolve_python_loaded_path;
mod resolve_python_module;
mod resolve_relative_import;
mod try_with_extensions;
pub use build_python_module_index::build_python_module_index;
pub use is_esm_language::is_esm_language;
pub use is_external_import::is_external_import;
pub use is_python_external_head::is_python_external_head;
pub use lua_require_file::lua_require_file;
pub use python_dotted_name::python_dotted_name;
pub use python_module_index::PythonModuleIndex;
pub use resolve_import_path::resolve_import_path;
pub(crate) use resolve_python_loaded_path::resolve_python_loaded_path;
pub use resolve_python_module::resolve_python_module;
#[cfg(test)]
mod cpp_contract_tests;
#[cfg(test)]
mod build_python_module_index_tests;
#[cfg(test)]
mod built_sources_of_tests;
#[cfg(test)]
mod c_cpp_stdlib_headers_tests;
#[cfg(test)]
mod declared_python_roots_tests;
#[cfg(test)]
mod declared_root_dir_tests;
#[cfg(test)]
mod ini_tables_tests;
#[cfg(test)]
mod pytest_python_paths_tests;
#[cfg(test)]
mod extensions_for_tests;
#[cfg(test)]
mod find_source_for_emitted_tests;
#[cfg(test)]
mod indexed_spelling_tests;
#[cfg(test)]
mod indexed_target_tests;
#[cfg(test)]
mod is_external_import_tests;
#[cfg(test)]
mod is_python_external_head_tests;
#[cfg(test)]
mod is_within_dir_tests;
#[cfg(test)]
mod lua_require_file_tests;
#[cfg(test)]
mod own_config_candidates_tests;
#[cfg(test)]
mod python_dotted_name_tests;
#[cfg(test)]
mod python_module_at_tests;
#[cfg(test)]
mod python_module_under_tests;
#[cfg(test)]
mod python_root_heads_tests;
#[cfg(test)]
mod resolve_aliased_import_tests;
#[cfg(test)]
mod resolve_cpp_include_path_tests;
#[cfg(test)]
mod resolve_from_own_config_tests;
#[cfg(test)]
mod resolve_import_path_tests;
#[cfg(test)]
mod resolve_python_loaded_path_tests;
#[cfg(test)]
mod resolve_python_module_tests;
#[cfg(test)]
mod resolve_relative_import_tests;
#[cfg(test)]
mod test_fixture;
#[cfg(test)]
mod try_with_extensions_tests;
