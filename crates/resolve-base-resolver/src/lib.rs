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

mod common_js_export;
mod file_imports;
mod find_exported_symbol;
mod follow_re_exports;
mod import_strategy_impl;

mod js_import_resolver;
mod js_module_file;

mod resolve_cobol_copybook;
mod resolve_import_binding;
mod resolve_module_import_to_file;
mod resolve_path;
mod resolve_python_import;
mod resolve_python_module_member;
mod resolve_python_submodule_import;
mod resolve_via_import;
pub use resolve_base_exports::default_export_binding;
pub use resolve_base_exports::ExportWant;
pub use resolve_cobol_copybook::is_cobol_copybook_ref;
pub use js_module_file::is_js_path_import_ref;
pub use resolve_base_python::is_python_from_import_module;
pub use resolve_base_exports::is_stated_default_export;
pub use js_import_resolver::JsImportResolver;
pub use resolve_base_exports::local_export_aliases;
pub use follow_re_exports::REEXPORT_MAX_DEPTH;
