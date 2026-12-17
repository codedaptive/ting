//! `re_exports_of`: a barrel's re-exports, JS/TS or Python, read as the fork's context reads them (4fdda779
//! index.ts:1259-1279).

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_imports::extract_re_exports;
use ::resolve_base_model::types::ReExport;
use ::shared_model::Language;

/// The re-exports of `file_path`, parsed in the barrel's own language: TypeScript for a JS-family file (`.d.ts`,
/// `[cm]?tsx?`, `[cm]?jsx?`, `.ets`, any case), Python for `.py`, else `language`. None when the file cannot be read
/// or is empty.
pub(crate) fn re_exports_of(
    file_path: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
) -> Vec<ReExport> {
    let Some(content) = ctx.read_file(file_path).filter(|c| !c.is_empty()) else {
        return Vec::new();
    };
    let ext = file_path
        .rsplit_once('.')
        .map_or(String::new(), |(_, ext)| ext.to_ascii_lowercase());
    let js_family = ext == "ets"
        || matches!(
            ext.strip_prefix(['c', 'm']).unwrap_or(&ext),
            "ts" | "tsx" | "js" | "jsx"
        );
    let barrel_language = if js_family {
        Language::Typescript
    } else if ext == "py" {
        Language::Python
    } else {
        language
    };
    extract_re_exports(&content, barrel_language)
}
