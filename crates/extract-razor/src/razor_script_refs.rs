//! `razor_script_refs`: the fork's `RazorExtractor.processScriptBlocks` in `src/extraction/razor-extractor.ts`.

use std::collections::HashSet;

use ::source_model::js::is_js_space;
use ::source_model::js::js_view;
use extract_base::components::sfc_script_language;
use extract_base::sfc::{extract_script_block, script_blocks};
use super::script::{blank_razor_comments, blank_razor_in_script, is_javascript_block};
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::shared_model::NodeKind;

/// The executable scripts' external references, attributed to the component in each block's language.
/// Non-file, non-import node names across the blocks suppress references with matching root names; no nodes, edges
/// or errors escape, matching the fork's references-only result.
pub(crate) fn razor_script_refs(
    file_path: &str,
    units: &[u16],
    component_id: &str,
) -> ExtractionResult {
    let blanked = blank_razor_comments(units);
    let view = js_view(&blanked);
    let mut blocks = Vec::new();
    for block in script_blocks(&view) {
        let attrs = &view[block.attrs];
        if view[block.content.clone()].iter().all(|&c| is_js_space(c))
            || !is_javascript_block(attrs)
        {
            continue;
        }
        let language = sfc_script_language(attrs, Language::Razor);
        blocks.push((
            extract_script_block(
                file_path,
                &blank_razor_in_script(&blanked[block.content]),
                language,
            ),
            language,
            block.start_line,
        ));
    }
    let own: HashSet<&str> = blocks
        .iter()
        .flat_map(|(result, _, _)| &result.nodes)
        .filter(|node| !matches!(node.kind, NodeKind::File | NodeKind::Import))
        .map(|node| node.name.as_str())
        .collect();
    let mut references = Vec::new();
    for (result, language, start_line) in &blocks {
        for reference in &result.unresolved_references {
            if own.contains(reference.reference_name.split('.').next().unwrap_or("")) {
                continue;
            }
            let mut reference = reference.clone();
            reference.from_node_id = component_id.to_string();
            reference.line += start_line;
            reference.file_path = Some(file_path.to_string());
            reference.language = Some(*language);
            references.push(reference);
        }
    }
    // A kernel decline contributes no references; all block errors are discarded, as the fork keeps references only.
    ExtractionResult {
        unresolved_references: references,
        ..ExtractionResult::default()
    }
}
