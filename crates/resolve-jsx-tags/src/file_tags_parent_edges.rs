//! `FileTags::parent_edges`: a parent's jsx-render edges (4fdda779 callback-synthesizer.ts:2739-2793).

use std::collections::HashSet;

use ::resolve_base_model::types::crosses_code_boundary;
use ::shared_model::{Edge, Node};

use crate::file_tags::FileTags;
use crate::jsx_child::jsx_child;
use resolve_jsx_files::ImportsOf;
use resolve_jsx_candidates::MAX_JSX_CHILDREN;
use crate::push_rendered::push_rendered;

impl FileTags<'_> {
    /// An edge from `parent` to what each tag its span opens renders (`jsx_child`, then `scoped_child`), in the
    /// order the span first names them, at most `MAX_JSX_CHILDREN` new ones. A tag written only in a type argument
    /// or parameter list opens nothing; a child that is the parent, or in another code family, gets no edge.
    pub fn parent_edges(&self, parent: &Node, edges: &mut Vec<Edge>, seen: &mut HashSet<String>) {
        if parent.start_line == 0 || parent.end_line == 0 {
            return;
        }
        let names = self.span_of(parent);
        let imports = ImportsOf { cell: &self.imports, language: self.imports_language };
        let mut around = None;
        let mut added = 0;
        for (name, line) in &names.tags {
            if added >= MAX_JSX_CHILDREN {
                break;
            }
            if *line == 0 {
                continue;
            }
            let child = jsx_child(self.f, name, imports)
                .and_then(|child| self.scoped_child(parent, &names, (name, *line), child, &mut around));
            let Some(child) = child else {
                continue;
            };
            if child.id == parent.id || crosses_code_boundary(parent.language, child.language) {
                continue;
            }
            if push_rendered(edges, seen, parent, &child, name, false) {
                added += 1;
            }
        }
    }
}
