//! The page routes a SvelteKit route table holds (fork frameworks/sveltekit-router.ts:53-68).

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Language, Node, NodeKind};

const PAGE_SUFFIX: &str = "/+page.svelte";

/// The route nodes the Svelte resolver emitted for `+page.svelte` files (Svelte language, id
/// `route:<file>:<name>:1`), whose path starts with `/` and has no `*` rest parameter, which would match anything.
/// Read file by file from the indexed files ending `/+page.svelte`, in file order: `ResolutionContext` has no
/// by-kind lookup, and the fork's `isSvelteKitPage` admits no other file.
pub(crate) fn sveltekit_route_nodes(ctx: &dyn ResolutionContext) -> Vec<Node> {
    ctx.get_all_files()
        .iter()
        .filter(|file| file.ends_with(PAGE_SUFFIX))
        .flat_map(|file| ctx.get_nodes_in_file(file))
        .filter(|node| {
            node.kind == NodeKind::Route
                && node.language == Language::Svelte
                && node.file_path.ends_with(PAGE_SUFFIX)
                && node.id == format!("route:{}:{}:1", node.file_path, node.name)
                && node.name.starts_with('/')
                && !node.name.contains('*')
        })
        .collect()
}
