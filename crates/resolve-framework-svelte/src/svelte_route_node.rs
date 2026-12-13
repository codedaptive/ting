//! A SvelteKit `+page.svelte` as a route node (fork 4fdda779 src/resolution/frameworks/svelte.ts:154-190). Layout,
//! error and load files emit nothing: a layout or error page shares its page's URL (svelte.ts:162-166).

use crate::svelte_route_path::svelte_route_path;
use ::shared_model::{Language, Node, NodeKind};

/// svelte.ts:167: of the route files (svelte.ts:243-258), only a page is a URL.
const PAGE_FILE: &str = "+page.svelte";

/// The route node of a `+page.svelte` at `file_path`, stamped with `updated_at` (epoch milliseconds); `None` for any
/// other file.
pub(crate) fn svelte_route_node(file_path: &str, updated_at: i64) -> Option<Node> {
    if file_path.rsplit(['/', '\\']).next() != Some(PAGE_FILE) {
        return None;
    }
    let path = svelte_route_path(file_path)?;
    Some(Node {
        id: format!("route:{file_path}:{path}:1"),
        kind: NodeKind::Route,
        qualified_name: format!("{file_path}::route:{path}"),
        name: path,
        file_path: file_path.to_string(),
        // svelte.ts:183 picks TypeScript for a non-`.svelte` file, but only a `+page.svelte` reaches it.
        language: Language::Svelte,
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
    })
}
