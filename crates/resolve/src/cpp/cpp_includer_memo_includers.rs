//! `CppIncluderMemo::includers`.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::cpp_includer_memo::CppIncluderMemo;
use crate::name_match::match_by_file_path;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_path::is_external_import;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

impl CppIncluderMemo {
    /// Every file that includes `file`, directly or through the files that include it (fork `cppIncluders`,
    /// cpp-includers.ts:165-188).
    pub(super) fn includers(
        &self,
        file: &str,
        ctx: &dyn ResolutionContext,
        imports: &JsImportResolver,
    ) -> Rc<HashSet<String>> {
        if let Some(hit) = self.includers.borrow().get(file) {
            return Rc::clone(hit);
        }
        let by_name = self.includes_by_name(ctx);
        let mut found = HashSet::new();
        let mut queue = vec![file.to_owned()];
        let mut next = 0;
        while let Some(target) = queue.get(next).cloned() {
            next += 1;
            let name = file_name(&target);
            // `#include "foo"` can name `foo.h`: the include resolver tries extensions.
            let stem = name
                .rfind('.')
                .filter(|&dot| dot > 0)
                .map(|dot| &name[..dot]);
            for spelled in std::iter::once(name).chain(stem) {
                for include in by_name.get(spelled).into_iter().flatten() {
                    if include.file_path == file || found.contains(&include.file_path) {
                        continue;
                    }
                    if self.included_file(include, ctx, imports).as_deref() != Some(target.as_str())
                    {
                        continue;
                    }
                    found.insert(include.file_path.clone());
                    queue.push(include.file_path.clone());
                }
            }
        }
        let found = Rc::new(found);
        self.includers
            .borrow_mut()
            .insert(file.to_owned(), Rc::clone(&found));
        found
    }

    fn includes_by_name(&self, ctx: &dyn ResolutionContext) -> Rc<HashMap<String, Vec<Node>>> {
        if let Some(hit) = self.by_name.borrow().as_ref() {
            return Rc::clone(hit);
        }
        let mut by_name: HashMap<String, Vec<Node>> = HashMap::new();
        let mut c = ctx
            .get_nodes_by_language_and_kind(Language::C, NodeKind::Import)
            .into_iter()
            .peekable();
        let mut cpp = ctx
            .get_nodes_by_language_and_kind(Language::Cpp, NodeKind::Import)
            .into_iter()
            .peekable();
        let ordered = std::iter::from_fn(|| match (c.peek(), cpp.peek()) {
            (Some(a), Some(b))
                if (&a.file_path, a.start_line, &a.id) > (&b.file_path, b.start_line, &b.id) =>
            {
                cpp.next()
            }
            _ => c.next().or_else(|| cpp.next()),
        });
        for n in ordered {
            by_name
                .entry(file_name(&n.name).to_owned())
                .or_default()
                .push(n);
        }
        let by_name = Rc::new(by_name);
        *self.by_name.borrow_mut() = Some(Rc::clone(&by_name));
        by_name
    }

    /// The indexed file an `#include` names, the way its include edge resolves it, kept by import node id (fork
    /// `includedFile`, :67-84). An include the import resolver cannot place falls back to the file-path match unless it
    /// names a standard header (fork index.ts:878-880).
    fn included_file(
        &self,
        include: &Node,
        ctx: &dyn ResolutionContext,
        imports: &JsImportResolver,
    ) -> Option<String> {
        if let Some(hit) = self.targets.borrow().get(&include.id) {
            return hit.clone();
        }
        let reference = UnresolvedRef {
            from_node_id: include.id.clone(),
            reference_name: include.name.clone(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Imports),
            line: include.start_line,
            column: include.start_column,
            file_path: include.file_path.clone(),
            language: include.language,
            candidates: None,
            row_id: None,
            name_tail: None,
        };
        let target = imports
            .resolve_via_import(&reference, ctx)
            .or_else(|| {
                if matches!(include.language, Language::C | Language::Cpp)
                    && !is_external_import(
                        &include.name,
                        include.language,
                        ctx,
                        imports.config(),
                        None,
                    )
                {
                    match_by_file_path(&reference, ctx)
                } else {
                    None
                }
            })
            .and_then(|resolved| ctx.get_node_by_id(&resolved.target_node_id))
            .filter(|node| node.kind == NodeKind::File)
            .map(|node| node.file_path);
        self.targets
            .borrow_mut()
            .insert(include.id.clone(), target.clone());
        target
    }
}

/// The last segment of a path, either separator (`a/b.h` → `b.h`).
fn file_name(path: &str) -> &str {
    path.rfind(['/', '\\'])
        .map_or(path, |slash| &path[slash + 1..])
}
