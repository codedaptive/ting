//! `SwiftTypes::seen_modules`: the module names code in a file sees.

use std::collections::BTreeSet;
use std::sync::Arc;
use resolve_type_memo::ReExports;
use crate::swift_types::SwiftTypes;
use resolve_swift_module::swift_module_identity;
use shared_model::NodeKind;
use resolve_swift_paths::is_exported_import;
use resolve_swift_module::swift_module;
use shared_model::Language;

/// Adds the modules the module at `identity` re-exports to `seen`, queueing each new one in `pending`.
fn add(
    identity: &str,
    re_exports: &ReExports,
    seen: &mut BTreeSet<String>,
    pending: &mut Vec<String>,
) {
    for name in re_exports.by_identity.get(identity).into_iter().flatten() {
        if seen.insert(name.clone()) {
            pending.push(name.clone());
        }
    }
}

impl SwiftTypes<'_> {
    /// The module names code in `file_path` sees: those its own `import` nodes name, and, closed transitively, those any
    /// seen module re-exports, starting from the file's own module's re-exports. A name is matched to every module of
    /// that name that re-exports, as an `import` is matched by name alone.
    pub fn seen_modules(&self, file_path: &str) -> Arc<BTreeSet<String>> {
        if let Some(hit) = self.memo.seen.get(file_path) {
            return hit;
        }
        let re_exports = self.re_exports();
        let mut seen: BTreeSet<String> = self.imported_modules(file_path).as_ref().clone();
        // Every name in `pending` is in `seen` and is walked once: a cycle of re-exports ends.
        let mut pending: Vec<String> = seen.iter().cloned().collect();
        if let Some(own) = swift_module_identity(file_path) {
            add(&own, &re_exports, &mut seen, &mut pending);
        }
        while let Some(name) = pending.pop() {
            for identity in re_exports.by_name.get(&name).into_iter().flatten() {
                add(identity, &re_exports, &mut seen, &mut pending);
            }
        }
        self.memo.seen.put(file_path.to_string(), Arc::new(seen))
    }
}

impl SwiftTypes<'_> {
    /// The module names a file's `import` nodes name: each import's name before its first `.`.
    pub fn imported_modules(&self, file_path: &str) -> Arc<BTreeSet<String>> {
        if let Some(hit) = self.memo.imports.get(file_path) {
            return hit;
        }
        let names: BTreeSet<String> = self
            .ctx
            .shared_nodes_in_file(file_path)
            .iter()
            .filter(|n| n.kind == NodeKind::Import)
            .map(|n| n.name.split('.').next().unwrap_or("").to_string())
            .collect();
        self.memo
            .imports
            .put(file_path.to_string(), Arc::new(names))
    }
}

impl SwiftTypes<'_> {
    /// Every Swift import node, kept only where it is `@_exported` and its file is in a derivable SwiftPM module (a
    /// re-export from a file in no module re-exports into no module another file can import; that file's own imports
    /// already count for it). Swift's `@_exported` is module-wide: one file's re-export is seen by every importer of
    /// the module, and by every file of the module itself. Read once.
    pub fn re_exports(&self) -> Arc<ReExports> {
        if let Some(Some(hit)) = self.memo.re_exports.lock().ok().map(|g| g.clone()) {
            return hit;
        }
        let mut found = ReExports::default();
        for file in self.ctx.get_all_files() {
            let Some(identity) = swift_module_identity(&file) else {
                continue;
            };
            for node in self.ctx.shared_nodes_in_file(&file).iter() {
                if node.kind != NodeKind::Import
                    || node.language != Language::Swift
                    || !is_exported_import(node)
                {
                    continue;
                }
                let module = node.name.split('.').next().unwrap_or("").to_string();
                if !found.by_identity.contains_key(&identity) {
                    if let Some(own) = swift_module(&file) {
                        found
                            .by_name
                            .entry(own.name)
                            .or_default()
                            .insert(identity.clone());
                    }
                }
                found
                    .by_identity
                    .entry(identity.clone())
                    .or_default()
                    .insert(module);
            }
        }
        let found = Arc::new(found);
        if let Ok(mut slot) = self.memo.re_exports.lock() {
            *slot = Some(Arc::clone(&found));
        }
        found
    }
}
