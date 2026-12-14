//! Whether a caller file is a server- or client-side template view.
use ::shared_model::Language;

/// The fork's `TEMPLATE_VIEW_FILE` (`/\.(?:cshtml|razor|vue|svelte|astro)$/i`, `src/mcp/tools.ts`): a path whose
/// extension, case-insensitively, `detect_language` maps to Razor, Vue, Svelte or Astro.
pub(crate) fn is_template_view_file(path: &str) -> bool {
    matches!(
        ::source_model::detect_language(path, None, None),
        Language::Razor | Language::Vue | Language::Svelte | Language::Astro
    )
}
