//! Only module entry points and dependency apps in a top-level application resource carry graph structure.

use super::atom_text;
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

pub(crate) fn handle_app_resource(node: Node, ctx: &mut ExtractorContext) {
    let Some(props) = node.named_child(2).filter(|n| n.kind() == "list") else {
        return;
    };
    let mut cursor = props.walk();
    for prop in props.named_children(&mut cursor).filter(|n| n.kind() == "tuple") {
        let (Some(key), Some(value)) = (prop.named_child(0), prop.named_child(1)) else {
            continue;
        };
        if key.kind() != "atom" {
            continue;
        }
        match (atom_text(key, &ctx.walk_source()).as_str(), value.kind()) {
            ("mod", "tuple") => {
                if let Some(module) = value.named_child(0).filter(|n| n.kind() == "atom") {
                    let name = atom_text(module, &ctx.walk_source());
                    if !name.is_empty() {
                        ctx.add_ref(name, EdgeKind::References, module);
                    }
                }
            }
            ("applications" | "included_applications", "list") => {
                let mut cursor = value.walk();
                for app in value.named_children(&mut cursor).filter(|n| n.kind() == "atom") {
                    let name = atom_text(app, &ctx.walk_source());
                    if !name.is_empty() {
                        ctx.add_ref(name, EdgeKind::Imports, app);
                    }
                }
            }
            _ => {}
        }
    }
}
