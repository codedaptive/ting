//! `sfc_skeleton`: the start the fork's Svelte, Vue and Astro `extract` share.

use extract_base::components::{component_name, component_node};
use super::sfc_file_node;
use ::extract_base::markup::contains_edge;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;

/// The result a `language` component file `file_path` (with `js_view` `view` and extension `ext`) starts from: its
/// file node, its component node, and the file's `contains` edge to the component; with the component's id.
pub fn sfc_skeleton(
    file_path: &str,
    view: &[u8],
    language: Language,
    ext: &str,
    now: i64,
) -> (ExtractionResult, String) {
    let file = sfc_file_node(file_path, view, language, now);
    let component = component_node(file_path, view, language, &component_name(file_path, &[ext], false), now);
    let id = component.id.clone();
    let edges = vec![contains_edge(&file.id, &id)];
    (ExtractionResult { nodes: vec![file, component], edges, ..ExtractionResult::default() }, id)
}
