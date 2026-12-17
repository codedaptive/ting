//! `own_config_candidates`: where the importing app's own config reads a bare specifier from.

use super::is_esm_language::is_esm_language;
use resolve_base_model::context::ResolutionContext;
use resolve_base_aliases::alias_and_base_url_candidates;
use resolve_base_aliases::apply_aliases;
use resolve_base_config::ProjectConfig;
use ::shared_model::Language;

/// `scheme:` at the start of a specifier (`node:fs`, `https://x`).
fn has_scheme(import_path: &str) -> bool {
    let mut chars = import_path.chars();
    if !chars.next().is_some_and(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    for c in chars {
        match c {
            ':' => return true,
            c if c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '.' | '-') => {}
            _ => return false,
        }
    }
    false
}

/// The paths the config nearest the file (else the root's) maps the specifier to: the most specific `paths` pattern,
/// then `baseUrl`. A rooted specifier (`/imports/ui/icon`) is a path: tsc maps it through `paths` and never reads it
/// from `baseUrl`. `None` for a language that is not an ES module one, an empty or `//` or `scheme:` specifier, no
/// config, or no candidate.
pub fn own_config_candidates(
    import_path: &str,
    from_file: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
) -> Option<Vec<String>> {
    if !is_esm_language(language)
        || import_path.is_empty()
        || import_path.starts_with("//")
        || has_scheme(import_path)
    {
        return None;
    }
    let nearest = cfg.nearest_aliases(ctx, from_file);
    let config = nearest.as_deref().or_else(|| cfg.aliases(ctx))?;
    let candidates = if import_path.starts_with('/') {
        apply_aliases(import_path, config)
    } else {
        alias_and_base_url_candidates(import_path, config)
    };
    (!candidates.is_empty()).then_some(candidates)
}
