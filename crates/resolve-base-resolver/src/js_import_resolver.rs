//! `JsImportResolver`: the import resolver of the ES-module family, with its per-run caches.

use std::cell::OnceCell;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use resolve_base_modules::PythonModuleIndex;
use resolve_base_config::ProjectConfig;
use resolve_base_model::types::ImportMapping;
use resolve_base_model::types::ReExport;
use ::shared_model::Node;
use ::shared_model::Language;

/// Resolves a reference through its file's imports and re-exports (TypeScript, JavaScript, TSX, JSX, ArkTS, Svelte,
/// Vue, Astro), a C or C++ `#include` to the file it includes, and a Python import to the module's file or, through
/// `.py` barrels, to the definition it binds; as an
/// `ImportStrategy` it also tries a Java or Kotlin import by qualified name first, so a `ReferenceResolver` takes it
/// with `with_imports`. It holds, for one resolver run, the project's configuration and what it has read: import
/// specifiers resolved to files, each file's imports and re-exports, exported-symbol lookups, and the Python module
/// index. Build a new one after the files change; one instance serves
/// one `ResolutionContext`.
#[derive(Default)]
pub struct JsImportResolver {
    pub(super) cfg: ProjectConfig,
    pub(super) paths: RefCell<HashMap<String, Option<String>>>,
    pub(super) imports: RefCell<HashMap<String, Rc<Vec<ImportMapping>>>>,
    pub(super) re_exports: RefCell<HashMap<String, Rc<Vec<ReExport>>>>,
    pub(super) symbols: RefCell<HashMap<String, Option<Node>>>,
    /// The project's Python modules and roots, built on the first Python specifier this run resolves.
    pub(super) python_modules: OnceCell<PythonModuleIndex>,
}

impl JsImportResolver {
    /// The run's project configuration the resolver reads through: the one its import resolution loads, so a caller
    /// that also needs the configuration reads it once per run with the resolver.
    pub fn config(&self) -> &ProjectConfig {
        &self.cfg
    }
}

impl JsImportResolver {
    /// A resolver with empty caches.
    pub fn new() -> Self {
        Self::default()
    }
}

/// A key naming `rest` as read for `file` in `language`.
pub(super) fn cache_key(file: &str, language: Language, rest: &str) -> String {
    format!("{}\0{file}\0{rest}", language.as_str())
}
