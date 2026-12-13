//! `vb_known_namespaces`: every namespace the project's VB.NET code is declared in.

use std::collections::HashSet;

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, NodeKind};

use crate::read_vb_project_info::read_vb_project_info;
use crate::vb_full_segments::vb_full_segments;

/// Every namespace the project's VB.NET code is declared in, and each namespace around one, by full name
/// (lowercased, dot-joined, root namespace first): every prefix of each VB.NET namespace node's full segments, and of
/// each `.vb` file's project root namespace (fork `knownNamespaces`, vbnet-receivers.ts:857-875). The namespace nodes
/// are read file by file from `get_all_files`, the context having no lookup by kind.
pub fn vb_known_namespaces(ctx: &dyn ResolutionContext) -> HashSet<String> {
    let mut known = HashSet::new();
    let mut add = |segments: Vec<String>| {
        for i in 1..=segments.len() {
            known.insert(segments[..i].join("."));
        }
    };
    let files = ctx.get_all_files();
    for file in &files {
        for n in ctx.get_nodes_in_file(file) {
            if n.language == Language::Vbnet && n.kind == NodeKind::Namespace {
                add(vb_full_segments(&n, ctx));
            }
        }
    }
    for file in files.iter().filter(|file| file.to_ascii_lowercase().ends_with(".vb")) {
        add(read_vb_project_info(file, ctx).root);
    }
    known
}
