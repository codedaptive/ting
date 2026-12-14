use extract_base_context::Walker as _;
use crate::context::{NativeWalker, NodeExtra};
use ::shared_model::{EdgeKind, NodeKind};
use ::tree_sitter::Node;

impl NativeWalker<'_> {
    /// Record each default, named or namespace binding of a JavaScript or TypeScript import.
    pub(crate) fn emit_import_binding_refs(&mut self, node: Node) {
        let mut cursor = node.walk();
        let Some(clause) = node.named_children(&mut cursor).find(|c| c.kind() == "import_clause") else {
            return;
        };
        let mut cursor = clause.walk();
        for child in clause.named_children(&mut cursor) {
            match child.kind() {
                "identifier" => push_binding(self, Some(child)),
                "named_imports" => {
                    let mut specs = child.walk();
                    for spec in child.named_children(&mut specs) {
                        if spec.kind() == "import_specifier" {
                            push_binding(
                                self,
                                spec.child_by_field_name("alias")
                                    .or_else(|| spec.child_by_field_name("name"))
                                    .or_else(|| spec.named_child(0)),
                            );
                        }
                    }
                }
                "namespace_import" => {
                    let mut names = child.walk();
                    let identifier = child.named_children(&mut names).find(|c| c.kind() == "identifier");
                    push_binding(self, identifier.or_else(|| child.named_child(0)));
                }
                _ => {}
            }
        }
    }
}

fn push_binding(ctx: &mut NativeWalker, name: Option<Node>) {
    let Some(name) = name else {
        return;
    };
    let text = ctx.walk_source().node_text(name);
    if !text.is_empty() {
        ctx.add_ref(text.to_string(), EdgeKind::Imports, name);
    }
}

impl NativeWalker<'_> {
    /// The first file-level package wraps every declaration, even those written before it.
    pub(crate) fn extract_file_package(&mut self, root: Node) {
        let mut cursor = root.walk();
        let Some(package) = root
            .named_children(&mut cursor)
            .find(|n| self.extractor.package_types().contains(&n.kind()))
        else {
            return;
        };
        let Some(name) = self.extractor.hooks().extract_package(package, &self.walk_source()) else {
            return;
        };
        if let Some(index) = self.create_node(NodeKind::Namespace, &name, package, NodeExtra::default()) {
            self.push_scope(self.result.nodes[index].id.clone());
        }
    }
}
