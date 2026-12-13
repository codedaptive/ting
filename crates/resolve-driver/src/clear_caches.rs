//! `ReferenceResolver::clear_caches`.

use resolve_run_scope::next_run_id;
use crate::reference_resolver::ReferenceResolver;
use resolve_lua::LuaMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use std::sync::PoisonError;

impl ReferenceResolver<'_> {
    /// Clear graph, file and framework memoization without refreshing detection or per-language
    /// framework selections, and replace the name matcher's import resolver with a fresh one, so
    /// the project configuration is read again (as the fork drops its config in initialize,
    /// index.ts:521-524, and resetModuleConfig, :3390-3397). Use `initialize` when changed files or
    /// graph data may change which frameworks detect. The files and scans kept per resolver are all
    /// forgotten: the exact-name memo's (`ExactNameMemo::clear`: file texts, C#'s aliases and
    /// scopes, Kotlin's file scopes, Ruby's scope reading and the rest), each language's memo, and
    /// the Razor `@using` namespaces. The resolver takes a new run id (`next_run_id`), so the
    /// per-thread memos of a run (class member lines, class member types, Swift declarations)
    /// forget what an earlier run remembered the next time this resolver asks them.
    pub fn clear_caches(&mut self) {
        self.run = next_run_id();
        self.type_parameters.clear();
        self.cpp_templates.clear();
        self.cpp_usings.clear();
        self.cpp_bases.clear();
        self.c_macro_renames.clear();
        self.cpp_includers.clear();
        self.cpp_macros.clear();
        self.swift.clear();
        self.rust.clear();
        self.exact.clear();
        self.go.clear();
        self.pascal.clear();
        self.lua = LuaMemo::default();
        self.type_imports = JsImportResolver::new();
        self.razor_usings.get_mut().unwrap_or_else(PoisonError::into_inner).clear();
        for framework in self.frameworks.all() {
            framework.clear_caches();
        }
    }
}

impl ReferenceResolver<'_> {
    /// Clear owned caches before detection; forget the per-language selections from the previous detection.
    pub fn initialize(&mut self) {
        self.clear_caches();
        self.detected_frameworks = self.frameworks.detect(self.ctx);
        self.frameworks_by_language.get_mut().clear();
    }
}
