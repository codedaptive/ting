//! `extract_svelte`: the fork's `SvelteExtractor` (`src/extraction/svelte-extractor.ts`).

use std::time::Instant;

use ::source_model::js::js_view;
use ::extract_base::markup::now_ms;
use extract_base::components::sfc_script_language;
use extract_base::sfc::{
    covered_lines, extract_script_block, fold_script_result, pascal_tag_refs, script_blocks,
    sfc_skeleton, ScriptFold,
};
use super::{is_module_script, svelte_template_calls, SVELTE_RUNES};
use ::shared_model::ExtractionResult;
use ::shared_model::Language;

/// The Svelte component `file_path` with text `source`: its file holds its component (named without `.svelte`);
/// each `<script>` block through the kernel as TypeScript (`lang="ts"`) or JavaScript, folded into the component
/// (`fold_script_result`; instance scripts are per-instance, module scripts are not). `{…}` template calls and
/// PascalCase tags outside `<script>` and `<style>` elements with a body are the component's; self-closing ones'
/// attributes are markup. Every reference to a rune is dropped. Offsets are UTF-16 units;
/// `duration_ms` is the wall time of the whole call.
pub fn extract_svelte(file_path: &str, source: &str) -> ExtractionResult {
    let started = Instant::now();
    let units: Vec<u16> = source.encode_utf16().collect();
    let view = js_view(&units);
    let (mut out, component_id) = sfc_skeleton(file_path, &view, Language::Svelte, "svelte", now_ms());
    for block in script_blocks(&view) {
        let attrs = &view[block.attrs.clone()];
        let language = sfc_script_language(attrs, Language::Svelte);
        let result = extract_script_block(file_path, &units[block.content.clone()], language);
        let fold = ScriptFold {
            file_path: file_path.to_string(),
            component_id: component_id.clone(),
            line_offset: block.start_line,
            language: Language::Svelte,
            per_instance: !is_module_script(attrs),
        };
        fold_script_result(result, &fold, &mut out);
    }
    let covered = covered_lines(&view);
    out.unresolved_references.extend(svelte_template_calls(&view, &covered, &component_id, file_path));
    out.unresolved_references.extend(pascal_tag_refs(&view, &covered, &[], &component_id, file_path, Language::Svelte));
    out.unresolved_references.retain(|r| !SVELTE_RUNES.contains(&r.reference_name.as_str()));
    out.duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    out
}
