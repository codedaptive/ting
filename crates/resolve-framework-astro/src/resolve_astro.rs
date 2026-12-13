//! Astro resolution (fork 4fdda779 src/resolution/frameworks/astro.ts:51-102), in the fork's order: a page route's own
//! component, the `Astro` global, `astro:*` virtual module imports, then PascalCase components in Astro markup.

use crate::resolve_astro_component::resolve_astro_component;
use crate::resolve_page_component::resolve_page_component;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, ReferenceKind};

/// astro.ts:16-26, in the fork's order: framework-provided modules, not user code. Matched as plain prefixes
/// (astro.ts:70), so `astro:assets/utils` matches too.
const ASTRO_VIRTUAL_MODULES: [&str; 9] = [
    "astro:content",
    "astro:assets",
    "astro:actions",
    "astro:env",
    "astro:i18n",
    "astro:middleware",
    "astro:transitions",
    "astro:components",
    "astro:schema",
];

/// astro.ts:63,74: the global and the virtual modules are Astro's by name, so the match is certain.
const FRAMEWORK_CONFIDENCE: f64 = 1.0;

/// astro.ts:95: a name-based component pick.
const COMPONENT_CONFIDENCE: f64 = 0.8;

pub(crate) fn resolve_astro(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    if let Some(page) = resolve_page_component(r, ctx) {
        return Some(page);
    }
    let name = r.reference_name.as_str();
    // The `Astro` global (Astro.props, Astro.url, ...) is runtime-provided in every component's frontmatter; resolving
    // it to the referencing node keeps it from name-matching a user symbol named Astro (astro.ts:56-66).
    let is_global = name == "Astro" || name.starts_with("Astro.");
    let is_virtual_import = r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports)
        && ASTRO_VIRTUAL_MODULES.iter().any(|prefix| name.starts_with(prefix));
    if is_global || is_virtual_import {
        return Some(ResolvedRef::new(r, &r.from_node_id, FRAMEWORK_CONFIDENCE, ResolvedBy::Framework));
    }
    // Template tags arrive as references and frontmatter usages as calls. Only Astro markup counts: a `.ts` file's
    // `Page` (Playwright's) is no `Page.astro` (astro.ts:80-89).
    let is_component_use = matches!(
        r.reference_kind,
        ReferenceKind::Edge(EdgeKind::References | EdgeKind::Calls)
    );
    if !(r.file_path.ends_with(".astro") && is_pascal_case(name) && is_component_use) {
        return None;
    }
    resolve_astro_component(name, &r.file_path, ctx)
        .map(|target| ResolvedRef::new(r, &target, COMPONENT_CONFIDENCE, ResolvedBy::Framework))
}

/// `^[A-Z][a-zA-Z0-9]*$` (astro.ts:168-170): an ASCII capital, then ASCII letters and digits.
fn is_pascal_case(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|first| first.is_ascii_uppercase())
        && chars.all(|c| c.is_ascii_alphanumeric())
}
