//! The import resolver of the ES-module family (fork `import-resolver.ts`: `resolveViaImport`, `findExportedSymbol`,
//! `resolveStaticMember` and the default-export helpers): links a reference to what its file imports, through re-export
//! chains, default exports (ES and CommonJS) and namespace members. A C or C++ `#include` links to the file it
//! includes, a COBOL copybook member (`COPY X.`) to the indexed file whose stem it names, and a Python module import
//! (`import a.b`, `from .a import x`, `from pkg import x`) to the module's file.
//! A Python name a bare `import X` or a from-import binds links to the module file it names, or follows the imports
//! through `.py` barrels (`from .impl import foo`, `from .more import *` within `__all__`) to its definition. A dotted
//! Python name whose receiver is an imported module (`certs.where()`, `pkg.mod.func()`, `mod.Klass.run()`) links to
//! the member that module binds.
//! `JsImportResolver` implements the driver's `ImportStrategy`, which answers a Java or Kotlin import first, by its
//! qualified name (`jvm`).
//!
//! A member read through an imported constant or variable holding an object literal (`d.f()` after `import { d }`)
//! links to the literal's member.
//!
//! Left to later features: ambient module declarations, an imported object literal's member whose property aliases
//! another binding (`{ f: g }`), imported instance members, and the imports of every other language but Java, Kotlin,
//! C, C++, COBOL and Python.

mod binding_kinds;
mod blank_js_comments;
mod cache_key;
mod call_through_modules;
mod common_js_default;
mod common_js_default_export;
mod common_js_export;
mod default_export_binding;
mod default_value;
mod esm_default_export;
mod export_want;
mod exported_by_name;
mod exported_member;
mod exported_nodes;
mod file_imports;
mod file_node_of;
mod file_re_exports;
mod find_exported_symbol;
mod follow_re_exports;
mod has_esm_default_export;
mod import_strategy_impl;
mod is_cobol_copybook_ref;
mod is_js_bare_module_ref;
mod is_js_family_file;
mod is_js_path_import_ref;
mod is_js_path_specifier;
mod is_python_from_import_module;
mod is_stated_default_export;
mod js_import_resolver;
mod js_import_resolver_config;
mod js_import_resolver_new;
mod js_module_file;
mod jvm;
mod local_export_aliases;
mod module_bindings_first;
mod module_member_through;
mod nodes_in_file_named;
mod python_bound;
mod python_package_binds;
mod python_star_allows;
mod re_export_source;
mod read_default_export;
mod reexport_max_depth;
mod resolve_c_include;
mod resolve_cobol_copybook;
mod resolve_import_binding;
mod resolve_module_import_to_file;
mod resolve_path;
mod resolve_python_import;
mod resolve_python_module_import;
mod resolve_python_module_member;
mod resolve_python_submodule_import;
mod resolve_static_member;
mod resolve_via_import;
mod stated_default;
mod stated_default_export;
mod unstated_default_guess;
mod wildcard_chain;
pub use default_export_binding::default_export_binding;
pub use export_want::ExportWant;
pub use exported_nodes::exported_nodes;
pub use is_cobol_copybook_ref::is_cobol_copybook_ref;
pub use is_js_path_import_ref::is_js_path_import_ref;
pub use is_python_from_import_module::is_python_from_import_module;
pub use is_stated_default_export::is_stated_default_export;
pub use js_import_resolver::JsImportResolver;
pub use local_export_aliases::local_export_aliases;
pub use python_star_allows::python_star_allows;
pub use reexport_max_depth::REEXPORT_MAX_DEPTH;
#[cfg(test)]
mod blank_js_comments_tests;
#[cfg(test)]
mod common_js_default_export_tests;
#[cfg(test)]
mod cpp_contract_tests;
#[cfg(test)]
mod default_export_binding_tests;
#[cfg(test)]
mod default_export_tests;
#[cfg(test)]
mod exported_by_name_tests;
#[cfg(test)]
mod exported_member_tests;
#[cfg(test)]
mod exported_nodes_tests;
#[cfg(test)]
mod file_imports_tests;
#[cfg(test)]
mod find_exported_symbol_tests;
#[cfg(test)]
mod follow_re_exports_tests;
#[cfg(test)]
mod import_strategy_impl_tests;
#[cfg(test)]
mod module_member_through_tests;
#[cfg(test)]
mod is_cobol_copybook_ref_tests;
#[cfg(test)]
mod is_js_family_file_tests;
#[cfg(test)]
mod is_js_path_specifier_tests;
#[cfg(test)]
mod is_python_from_import_module_tests;
#[cfg(test)]
mod is_stated_default_export_tests;
#[cfg(test)]
mod js_import_resolver_config_tests;
#[cfg(test)]
mod local_export_aliases_tests;
#[cfg(test)]
mod module_bindings_first_tests;
#[cfg(test)]
mod module_refs_tests;
#[cfg(test)]
mod python_package_binds_tests;
#[cfg(test)]
mod python_star_allows_tests;
#[cfg(test)]
mod read_default_export_tests;
#[cfg(test)]
mod resolve_c_include_tests;
#[cfg(test)]
mod resolve_cobol_copybook_tests;
#[cfg(test)]
mod resolve_import_binding_tests;
#[cfg(test)]
mod resolve_path_tests;
#[cfg(test)]
mod resolve_python_module_import_tests;
#[cfg(test)]
mod resolve_python_import_tests;
#[cfg(test)]
mod resolve_python_submodule_import_tests;
#[cfg(test)]
mod resolve_static_member_tests;
#[cfg(test)]
mod resolve_via_import_tests;
#[cfg(test)]
mod stated_default_export_tests;
#[cfg(test)]
mod test_fixture;
#[cfg(test)]
mod wildcard_chain_tests;
