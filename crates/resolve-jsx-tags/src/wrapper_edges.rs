//! `wrapper_edges`: a wrapper component renders the component it wraps (4fdda779 callback-synthesizer.ts:2623-2647).

use std::cell::OnceCell;
use std::collections::HashSet;

use ::resolve_base_model::types::crosses_code_boundary;
use ::shared_model::{Edge, Node, NodeKind};

use resolve_react_loaders::wrapped_component_name;

use resolve_jsx_files::ImportsOf;
use resolve_jsx_files::JsxFile;
use resolve_jsx_candidates::is_js_family;
use crate::push_rendered::push_rendered;
use crate::wrapped_child::wrapped_child;

/// An edge from each JS-family component of the file that wraps another — outline's `const NudeButton =
/// styled(ActionButton)`, a `memo(Button)` — to the component it wraps, with no tag to read; without it a render
/// flow through the wrapper ends there. The name binds where the file binds it (`wrapped_child`), so a package's
/// `styled(Link)` renders nothing here. Any JS-family file: a styles `.ts` file declares wrappers too.
pub(crate) fn wrapper_edges(f: &JsxFile<'_>, in_file: &[Node], edges: &mut Vec<Edge>, seen: &mut HashSet<String>) {
    let cell = OnceCell::new();
    for wrapper in in_file {
        if wrapper.kind != NodeKind::Component || !is_js_family(wrapper.language) {
            continue;
        }
        let Some(name) = wrapped_component_name(wrapper, f.ctx) else {
            continue;
        };
        let imports = ImportsOf { cell: &cell, language: wrapper.language };
        let Some(child) = wrapped_child(f, &name, imports) else {
            continue;
        };
        if child.id != wrapper.id && !crosses_code_boundary(wrapper.language, child.language) {
            push_rendered(edges, seen, wrapper, &child, &name, true);
        }
    }
}
