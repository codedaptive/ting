//! `rust_declared_items`: the items a module declares under a name at its own level.

use resolve_receiver_words::is_rust_module_item_kind;
use resolve_rust_roots::RustModule;
use resolve_rust_roots::rust_node_offset;
use resolve_rust_uses::rust_block_at;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;
use shared_model::Language;
use shared_model::Node;
use shared_model::Visibility;

/// The items `m` declares as `name` at its own level (the fork's `rustDeclaredItems`): not in a module it declares
/// inline, nor inside a function (an item in a function body is qualified by it, `outer::Inner`; an inline module adds
/// nothing). A crate root's `alt` file counts as the root. With `public_only`, only its `pub` ones (a trait or const
/// records no visibility, and counts).
pub(crate) fn rust_declared_items(
    m: &RustModule,
    name: &str,
    cx: RustCx,
    public_only: bool,
) -> Vec<Node> {
    let mut out = Vec::new();
    for file in std::iter::once(&m.file).chain(m.alt.iter()) {
        let layout = rust_uses_of(file, cx);
        let block = if *file == m.file { m.block } else { None };
        for n in cx.ctx.shared_nodes_in_file(file).iter() {
            let item = n.name == name
                && n.language == Language::Rust
                && n.qualified_name == name
                && is_rust_module_item_kind(n.kind);
            if !item || (public_only && n.visibility == Some(Visibility::Private)) {
                continue;
            }
            if rust_block_at(
                &layout.blocks,
                rust_node_offset(n, &layout.line_starts, cx),
            ) == block
            {
                out.push(n.clone());
            }
        }
    }
    out
}
