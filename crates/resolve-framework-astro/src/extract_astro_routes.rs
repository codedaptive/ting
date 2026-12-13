//! Astro's file-based routes (fork 4fdda779 src/resolution/frameworks/astro.ts:104-163): under `src/pages/`, an
//! `.astro` file is a page and a `.ts`, `.js` or `.mjs` file an API endpoint. A page names its file's component; an
//! endpoint references each HTTP verb it exports. `.md` and `.mdx` pages exist too but are not indexed as source.

use crate::astro_route_path::astro_route_path;
use crate::page_component_ref::page_component_ref;
use resolve_framework_api::FrameworkExtractionResult;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};
use regex::Regex;
use std::sync::LazyLock;

// Each pattern is a literal that compiles; a `None` (it did not) answers as the fork's no-match would: no pages
// directory or route extension means no route, no config suffix keeps the route, no endpoint pattern finds no verb.
static PAGES_DIR: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?:^|/)src/pages/").ok());
static ROUTE_EXTENSION: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\.(astro|ts|js|mjs)$").ok());
static CONFIG_FILE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\.config\.[a-z]+$").ok());
/// An endpoint's exported handler, `export const GET` or `export async function POST` (astro.ts:162-163). `\b` is
/// ASCII, as in JavaScript, so `GETé` still ends at `GET`.
static ENDPOINT_EXPORT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"(?m)^\s*export\s+(?:(?:async\s+)?function\s+(GET|POST|PUT|PATCH|DELETE|OPTIONS|HEAD|ALL)(?-u:\b)|const\s+(GET|POST|PUT|PATCH|DELETE|OPTIONS|HEAD|ALL)(?-u:\b))",
    )
    .ok()
});

/// The route node and its references for `file`, or nothing when it is not a route: outside `src/pages/`, another
/// extension, under an `_`-prefixed segment (Astro excludes those from routing), or a stray `*.config.*`. The node is
/// stamped with `updated_at`.
pub(crate) fn extract_astro_routes(file: &str, content: &str, updated_at: i64) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    // Backslashes become slashes byte for byte, so offsets into `normalized` hold for `file` too.
    let normalized = file.replace('\\', "/");
    let Some(pages) = PAGES_DIR.as_ref().and_then(|re| re.find(&normalized)) else {
        return result;
    };
    if !ROUTE_EXTENSION.as_ref().is_some_and(|re| re.is_match(&normalized)) {
        return result;
    }
    let after_pages = &normalized[pages.end()..];
    let base = after_pages.rsplit('/').next().unwrap_or_default();
    let is_config = CONFIG_FILE.as_ref().is_some_and(|re| re.is_match(base));
    if after_pages.split('/').any(|segment| segment.starts_with('_')) || is_config {
        return result;
    }
    let path = astro_route_path(after_pages);
    let is_page = normalized.ends_with(".astro");
    let language = if is_page { Language::Astro } else { Language::Typescript };
    let route = route_node(file, path, language, updated_at);
    if is_page {
        result.references.push(page_component_ref(&route, ".astro", Language::Astro));
    } else if let Some(endpoint_export) = ENDPOINT_EXPORT.as_ref() {
        for caps in endpoint_export.captures_iter(content) {
            let (Some(whole), Some(verb)) = (caps.get(0), caps.get(1).or_else(|| caps.get(2))) else {
                continue;
            };
            let newlines = content[..whole.start()].bytes().filter(|byte| *byte == b'\n').count();
            result.references.push(UnresolvedRef {
                from_node_id: route.id.clone(),
                reference_name: verb.as_str().to_string(),
                reference_kind: ReferenceKind::Edge(EdgeKind::References),
                line: u32::try_from(newlines).unwrap_or(u32::MAX).saturating_add(1),
                column: 0,
                file_path: file.to_string(),
                language,
                candidates: Some(vec![verb.as_str().to_string()]),
                row_id: None,
                name_tail: None,
            });
        }
    }
    result.nodes.push(route);
    result
}

/// The route at line 1, columns 0/0, keyed by the original (unnormalized) file path (astro.ts:130-142), stamped with
/// `updated_at`.
fn route_node(file: &str, path: String, language: Language, updated_at: i64) -> Node {
    Node {
        id: format!("route:{file}:{path}:1"),
        kind: NodeKind::Route,
        qualified_name: format!("{file}::route:{path}"),
        name: path,
        file_path: file.to_string(),
        language,
        start_line: 1,
        end_line: 1,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at,
    }
}
