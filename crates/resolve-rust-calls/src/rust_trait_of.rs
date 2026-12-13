//! `rust_trait_of`: a trait's own declaration is not an impl on a namesake type.

use resolve_rust_context::RustCx;
use shared_model::Node;
use shared_model::NodeKind;

pub fn rust_trait_of(method: &Node, cx: RustCx) -> Option<Node> {
    let owner = method
        .qualified_name
        .rsplit_once("::")?
        .0
        .rsplit("::")
        .next()?;
    cx.ctx
        .shared_nodes_in_file(&method.file_path)
        .iter()
        .find(|t| {
            t.kind == NodeKind::Trait
                && t.name == owner
                && t.start_line <= method.start_line
                && t.end_line >= method.start_line
        })
        .cloned()
}
