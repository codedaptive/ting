//! `CppMacroMemo::include`.

use std::collections::HashMap;

use crate::cpp_macro_memo::CppMacroMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_resolver::JsImportResolver;
use shared_text::posix_normalize;
use shared_model::Language;

impl CppMacroMemo {
    /// The project file `#include "spec"` (`quoted`) or `#include <spec>` in `file` names, remembered per language,
    /// file and spelling (fork `resolveInclude`, cpp-macro-visibility.ts:248-282): a quoted spec beside `file` that
    /// stays inside the root and exists; else what the import resolver finds; else the one indexed file whose path is
    /// the spec or ends with `/spec`.
    pub(crate) fn include(
        &self,
        file: &str,
        quoted: bool,
        spec: &str,
        language: Language,
        ctx: &dyn ResolutionContext,
        imports: &JsImportResolver,
    ) -> Option<String> {
        let key = (language, file.to_owned(), quoted, spec.to_owned());
        if let Some(hit) = self.includes.borrow().get(&key) {
            return hit.clone();
        }
        let normalized = spec.replace('\\', "/");
        let folder = file.rfind('/').map_or(".", |at| &file[..at]);
        let local = posix_normalize(&format!("{folder}/{normalized}"));
        let target = if quoted && !local.starts_with("../") && !local.starts_with('/') && ctx.file_exists(&local) {
            Some(local)
        } else {
            imports.resolve_path(ctx, spec, file, language)
        }
        .or_else(|| self.sole_by_basename(&normalized, ctx));
        self.includes.borrow_mut().insert(key, target.clone());
        target
    }

    /// The one indexed file whose path is `normalized` or ends with `/normalized`, looked up by basename in a map
    /// built on first use.
    fn sole_by_basename(&self, normalized: &str, ctx: &dyn ResolutionContext) -> Option<String> {
        let mut by_basename = self.by_basename.borrow_mut();
        let map = by_basename.get_or_insert_with(|| {
            let mut map: HashMap<String, Vec<String>> = HashMap::new();
            for f in ctx.get_all_files() {
                let base = f[f.rfind('/').map_or(0, |at| at + 1)..].to_owned();
                map.entry(base).or_default().push(f);
            }
            map
        });
        let base = &normalized[normalized.rfind('/').map_or(0, |at| at + 1)..];
        let suffix = format!("/{normalized}");
        let mut matches = map
            .get(base)?
            .iter()
            .filter(|f| f.as_str() == normalized || f.ends_with(&suffix));
        match (matches.next(), matches.next()) {
            (Some(only), None) => Some(only.clone()),
            _ => None,
        }
    }
}
