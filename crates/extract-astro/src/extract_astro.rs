//! `extract_astro`: the fork's `AstroExtractor` (`src/extraction/astro-extractor.ts`).

use std::ops::Range;
use std::time::Instant;

use ::source_model::js::js_view;
use ::extract_base::markup::now_ms;
use extract_base::sfc::{
    covered_lines, extract_script_block, fold_script_result, pascal_tag_refs, script_blocks, sfc_skeleton,
    ScriptFold,
};
use super::{astro_template_calls, find_frontmatter};
use ::shared_model::ExtractionResult;
use ::shared_model::Language;

/// Astro's own components: compiler-provided (`<Fragment>`) or shipped by `astro:components`, not user code.
const ASTRO_BUILTIN_COMPONENTS: [&str; 3] = ["Fragment", "Code", "Debug"];

/// The Astro component `file_path` with text `source`: its file holds its component (named without `.astro`);
/// the `---` frontmatter, then each `<script>` block, through the kernel as TypeScript, folded as per-instance
/// (frontmatter runs on every render; a `<script>` is the page's own client code). Template calls and PascalCase
/// tags other than Astro's own are the component's, outside frontmatter (fences included) and `<script>` and
/// `<style>` elements with a body; self-closing elements' attributes are markup. Offsets are UTF-16 units;
/// `duration_ms` is the wall time of the whole call.
pub fn extract_astro(file_path: &str, source: &str) -> ExtractionResult {
    let started = Instant::now();
    let units: Vec<u16> = source.encode_utf16().collect();
    let view = js_view(&units);
    let (mut out, component_id) = sfc_skeleton(file_path, &view, Language::Astro, "astro", now_ms());
    let frontmatter = find_frontmatter(&view);
    let mut blocks: Vec<(Range<usize>, u32)> = frontmatter.iter().map(|f| (f.content.clone(), f.start_line)).collect();
    blocks.extend(script_blocks(&view).into_iter().map(|b| (b.content, b.start_line)));
    for (content, start_line) in blocks {
        let result = extract_script_block(file_path, &units[content], Language::Typescript);
        let fold = ScriptFold {
            file_path: file_path.to_string(),
            component_id: component_id.clone(),
            line_offset: start_line,
            language: Language::Astro,
            per_instance: true,
        };
        fold_script_result(result, &fold, &mut out);
    }
    let mut covered: Vec<(u32, u32)> = frontmatter.iter().map(|f| (f.start_line - 1, f.end_line)).collect();
    covered.extend(covered_lines(&view));
    out.unresolved_references.extend(astro_template_calls(&view, &covered, &component_id, file_path));
    let tags = pascal_tag_refs(&view, &covered, &ASTRO_BUILTIN_COMPONENTS, &component_id, file_path, Language::Astro);
    out.unresolved_references.extend(tags);
    out.duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    out
}
