//! `SwiftTypes::swift_supertype_chain`: a type's project supertypes and protocols, nearest first.

use std::collections::HashSet;

use resolve_swift_paths::Chain;
use crate::swift_types::SwiftTypes;
use resolve_swift_builtins::is_swift_raw_value_type;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

impl SwiftTypes<'_> {
    /// The project supertypes and protocols of the type at `path` whose nodes are `roots`, transitively, nearest first,
    /// each with its declaration and extensions (fork `swiftSupertypeChain`). Read from each node's own resolved
    /// `extends`/`implements` targets (`get_supertype_nodes`), never the source text, so a nested type's clause is the
    /// nested type's and an extension's conformance counts:
    ///
    /// - a resolved target is followed when it is a class or a protocol (a struct or enum is no supertype); a class
    ///   only from a class declaration, since a struct, enum or extension inherits from no class (such an edge is a
    ///   bare entry naming an external type that landed on a project class of the same name);
    /// - a name that resolved to nothing (`get_unresolved_supertype_names`) adds the project's extensions of it when the
    ///   project declares no such type (`struct HV: View` with only `extension View {}`), except an enum's stdlib
    ///   raw-value type (`enum K: String`).
    ///
    /// Every supertype is visited once, so an inheritance cycle ends the walk.
    pub fn swift_supertype_chain(&self, roots: &[Node], path: &str) -> Chain {
        let mut chain: Chain = Vec::new();
        let mut seen: HashSet<String> = HashSet::from([path.to_string()]);
        let mut frontier: Vec<Node> = roots.to_vec();
        while !frontier.is_empty() {
            let mut next: Vec<Node> = Vec::new();
            let mut visit = |seen: &mut HashSet<String>, sup_path: String, nodes: Vec<Node>| {
                if seen.insert(sup_path.clone()) {
                    next.extend(nodes.iter().cloned());
                    chain.push((sup_path, nodes));
                }
            };
            for n in &frontier {
                let inherits_class = n.kind == NodeKind::Class && !self.is_extension(n);
                for sup in self.ctx.get_supertype_nodes(&n.id) {
                    let kind_ok = matches!(
                        sup.kind,
                        NodeKind::Class | NodeKind::Interface | NodeKind::Protocol
                    );
                    if sup.language != Language::Swift || !kind_ok || self.is_extension(&sup) {
                        continue;
                    }
                    if sup.kind == NodeKind::Class && !inherits_class {
                        continue;
                    }
                    let sup_path = self.type_path(&sup);
                    if !seen.contains(&sup_path) {
                        let nodes = self.type_nodes_at(&sup, &sup_path);
                        visit(&mut seen, sup_path, nodes);
                    }
                }
                for name in self.ctx.get_unresolved_supertype_names(&n.id) {
                    if n.kind == NodeKind::Enum && is_swift_raw_value_type(&name) {
                        continue;
                    }
                    for (sup_path, nodes) in self.extensions_only(&name) {
                        visit(&mut seen, sup_path, nodes);
                    }
                }
            }
            frontier = next;
        }
        chain
    }
}
