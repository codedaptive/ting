//! `extract_vue`: the fork's `VueExtractor` (`src/extraction/vue-extractor.ts`).

use std::sync::LazyLock;
use std::time::Instant;

use regex::bytes::Regex;

use ::source_model::js::js_regex;
use ::source_model::js::js_view;
use ::extract_base::markup::now_ms;
use extract_base::components::sfc_script_language;
use extract_base::sfc::{
    extract_script_block, fold_script_result, script_blocks, sfc_skeleton, ScriptFold,
};
use super::{add_options_members, vue_tag_refs, vue_template_call_refs};
use ::shared_model::ExtractionResult;
use ::shared_model::Language;

static SETUP: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"\bsetup\b", ""));

/// The extraction of the Vue single-file component `file_path` with text `source`: its file node holding its
/// component node (named for the file without `.vue`); each `<script>` block through the kernel as TypeScript,
/// TSX or JavaScript (`sfc_script_language`), a non-`setup` block with its Options API members as method nodes
/// (`add_options_members`), each folded into the component (`<script setup>` per-instance, a plain `<script>`
/// not); then the component tags of the markup (`vue_tag_refs`) and the calls of its root template
/// (`vue_template_call_refs`), as the component's. Offsets are UTF-16 units; `duration_ms` is the wall time of the
/// whole call.
pub fn extract_vue(file_path: &str, source: &str) -> ExtractionResult {
    let started = Instant::now();
    let now = now_ms();
    let units: Vec<u16> = source.encode_utf16().collect();
    let view = js_view(&units);
    let (mut out, component_id) = sfc_skeleton(file_path, &view, Language::Vue, "vue", now);
    let owner = out.nodes[1].name.clone();
    for block in script_blocks(&view) {
        let attrs = &view[block.attrs.clone()];
        let is_setup = SETUP.as_ref().is_some_and(|re| re.is_match(attrs));
        let content = &units[block.content.clone()];
        let mut result = extract_script_block(file_path, content, sfc_script_language(attrs, Language::Vue));
        if !is_setup {
            add_options_members(content, block.start_line, &mut result, &owner, file_path, now);
        }
        let fold = ScriptFold {
            file_path: file_path.to_string(),
            component_id: component_id.clone(),
            line_offset: block.start_line,
            language: Language::Vue,
            per_instance: is_setup,
        };
        fold_script_result(result, &fold, &mut out);
    }
    out.unresolved_references.extend(vue_tag_refs(&view, &component_id, file_path));
    let component = out.nodes[1].clone();
    let (edges, refs) = vue_template_call_refs(&units, &out.nodes, &component, file_path);
    out.edges.extend(edges);
    out.unresolved_references.extend(refs);
    out.duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    out
}
