use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::project_config::ProjectConfig;
use ::shared::{Edge, Node};

use crate::synthesis::jsx_code::jsx_code;
use crate::synthesis::SynthesisGraph;

use super::file_tags::FileTags;
use super::has_markup::has_markup;
use super::jsx_candidate_files::jsx_candidate_files;
use super::jsx_file::JsxFile;
use super::wrapper_edges::wrapper_edges;
use super::wraps_component::wraps_component;

pub fn jsx_child_edges(_graph: &dyn SynthesisGraph, ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let cfg = ProjectConfig::default();
    let exports = RefCell::new(HashMap::new());
    let mut edges = Vec::new();
    let mut seen = HashSet::new();
    for (file, in_file) in jsx_candidate_files(ctx) {
        let Some(content) = ctx.read_file(&file).filter(|content| !content.is_empty()) else {
            continue;
        };
        let has_tags = has_markup(&content);
        let wraps = wraps_component(&content);
        if !has_tags && !wraps {
            continue;
        }
        let f = JsxFile::new(ctx, &cfg, &file, &exports);
        if wraps {
            wrapper_edges(&f, &in_file, &mut edges, &mut seen);
        }
        if has_tags {
            tag_edges(&f, &in_file, &content, &mut edges, &mut seen);
        }
    }
    edges
}

/// Every parent's tag edges in one file: its functions, then its top-level values, then the file.
fn tag_edges(f: &JsxFile<'_>, in_file: &[Node], content: &str, edges: &mut Vec<Edge>, seen: &mut HashSet<String>) {
    let code = jsx_code(content);
    let Some(tags) = FileTags::new(f, in_file, code.as_deref(), code.as_deref().unwrap_or(content)) else {
        return;
    };
    let parents: Vec<&Node> = tags
        .fns
        .iter()
        .copied()
        .chain(&tags.owners.values)
        .chain(&tags.owners.file)
        .collect();
    for parent in parents {
        tags.parent_edges(parent, edges, seen);
    }
}
