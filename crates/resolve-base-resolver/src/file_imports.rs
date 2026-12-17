//! `JsImportResolver::file_imports` and `file_re_exports`: what a file imports and re-exports, read once.

use std::rc::Rc;
use super::js_import_resolver::cache_key;
use super::js_import_resolver::JsImportResolver;
use resolve_base_model::context::ResolutionContext;
use resolve_base_imports::extract_import_mappings;
use resolve_base_model::types::ImportMapping;
use ::shared_model::Language;
use resolve_base_exports::is_js_family_file;
use resolve_base_imports::extract_re_exports;
use resolve_base_model::types::ReExport;
use resolve_base_model::types::UnresolvedRef;

impl JsImportResolver {
    /// The import bindings of `file` (none when the file cannot be read).
    pub fn file_imports(
        &self,
        ctx: &dyn ResolutionContext,
        file: &str,
        language: Language,
    ) -> Rc<Vec<ImportMapping>> {
        let key = cache_key(file, language, "");
        if let Some(hit) = self.imports.borrow().get(&key) {
            return hit.clone();
        }
        let mappings = ctx
            .read_file(file)
            .map(|content| extract_import_mappings(file, &content, language))
            .unwrap_or_default();
        let shared = Rc::new(mappings);
        self.imports.borrow_mut().insert(key, shared.clone());
        shared
    }
}

impl JsImportResolver {
    /// The re-exports of `file` (none when the file cannot be read).
    ///
    /// Memoized by the file alone, as the fork's re-export memo is (index.ts:1260-1277 at 4fdda779): a barrel that
    /// is neither script nor `.py` is read in the language of the first importer that asks, and every later importer
    /// gets that reading. A fork bug kept for parity.
    /// Reading each importer in its own language would give different results.
    pub fn file_re_exports(
        &self,
        ctx: &dyn ResolutionContext,
        file: &str,
        language: Language,
    ) -> Rc<Vec<ReExport>> {
        let key = file.to_string();
        if let Some(hit) = self.re_exports.borrow().get(&key) {
            return hit.clone();
        }
        // What matters is the BARREL file's own language, not the importer's: a Svelte or Vue importer threads its
        // language down the chase, which would make the scan of a `.ts` barrel return nothing. A `.py` barrel (a
        // package `__init__.py`) re-exports through its imports, so it is read as Python.
        let lower = file.to_ascii_lowercase();
        let barrel_language = if is_js_family_file(&lower) || lower.ends_with(".ets") {
            Language::Typescript
        } else if lower.ends_with(".py") {
            Language::Python
        } else {
            language
        };
        let found = ctx
            .read_file(file)
            .map(|content| extract_re_exports(&content, barrel_language))
            .unwrap_or_default();
        let shared = Rc::new(found);
        self.re_exports.borrow_mut().insert(key, shared.clone());
        shared
    }
}

impl JsImportResolver {
    /// The module the reference's file passes `name` on from with `export { name } from './x'` (or `export { name as
    /// alias } from './x'`), `name` being what that module calls it, when exactly one module does. A re-export binds no
    /// local name, so the file's import bindings never hold it.
    pub fn re_export_source(
        &self,
        name: &str,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<String> {
        let mut found: Option<&String> = None;
        let re_exports = self.file_re_exports(ctx, &r.file_path, r.language);
        for rex in re_exports.iter() {
            let ReExport::Named {
                original_name,
                source,
                ..
            } = rex
            else {
                continue;
            };
            if original_name != name {
                continue;
            }
            if found.is_some_and(|prior| prior != source) {
                return None;
            }
            found = Some(source);
        }
        found.cloned()
    }
}
