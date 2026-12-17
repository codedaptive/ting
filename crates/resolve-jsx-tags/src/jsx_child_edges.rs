//! `jsx_child_edges`: the jsx-render synthesis pass, the fork's `reactJsxChildEdges` (4fdda779
//! callback-synthesizer.ts:2555-2796).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_config::ProjectConfig;
use ::shared_model::{Edge, Node};

use resolve_jsx_code::jsx_code;
use resolve_synthesis_graph::SynthesisGraph;

use crate::file_tags::FileTags;
use resolve_jsx_candidates::has_markup;
use resolve_jsx_files::JsxFile;
use crate::wrapper_edges::wrapper_edges;
use crate::wraps_component::wraps_component;

/// A component that returns `<Child …/>` mounts Child — React calls it — but JSX is no static call, so a render
/// tree breaks at each JSX hop. This links each parent to each capitalized child it renders: a method, function
/// or component, or, for a tag outside all of those, the top-level value or the file that holds it (#2587), and
/// each wrapper component to what it wraps (`wrapper_edges`). Edges are heuristic calls at the parent's first line,
/// `synthesizedBy: "jsx-render"`, `via` the tag's name, once per pair, in file order. Only a file with markup or a
/// wrapper call is read, and only a JSX language's nodes hold tags: a `.ts` file's `<Name>` is a type assertion,
/// a C string's `"<Foo/>"` text. A tag in a comment or a string is text (`jsx_code`). Reads go through `ctx`, as
/// the fork's do; `_graph` is the pass shape's.
pub fn jsx_child_edges(_graph: &dyn SynthesisGraph, ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let cfg = ProjectConfig::default();
    let exports = RefCell::new(HashMap::new());
    let mut edges = Vec::new();
    let mut seen = HashSet::new();
    for file in ctx.get_all_files() {
        let Some(content) = ctx.read_file(&file).filter(|content| !content.is_empty()) else {
            continue;
        };
        let has_tags = has_markup(&content);
        let wraps = wraps_component(&content);
        if !has_tags && !wraps {
            continue;
        }
        let f = JsxFile::new(ctx, &cfg, &file, &exports);
        let in_file = ctx.get_nodes_in_file(&file);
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
