
use std::collections::HashSet;
use std::rc::Rc;

use ::shared::{Language, Node, NodeKind};

use super::go_type_parameter_names;
use super::go_types::GoTypes;
use super::is_go_true_alias;

impl GoTypes<'_> {
    pub(super) fn types_fit(&self, s: &Node, iface: &Node) -> bool {
        let mut closure = self.embed_closure(&s.id);
        closure.extend(self.embed_closure(&iface.id));
        let parameters: HashSet<String> = closure.iter().flat_map(|t| self.type_parameters(t).to_vec()).collect();
        let open = |written: &Option<String>| {
            written.as_ref().is_none_or(|t| {
                t.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .any(|word| parameters.contains(word) || self.true_alias(word))
            })
        };
        let same_type = |a: &Option<String>, b: &Option<String>| a == b || open(a) || open(b);
        let have = self.method_types(&s.id);
        self.method_types(&iface.id).iter().all(|(name, wanted)| {
            let (Some(wanted), Some(Some(got))) = (wanted, have.get(name)) else {
                return true;
            };
            wanted.iter().any(|want| {
                got.iter().any(|types| {
                    types.len() != want.len() || types.iter().zip(want).all(|(t, w)| same_type(t, w))
                })
            })
        })
    }

    fn true_alias(&self, word: &str) -> bool {
        if word.is_empty() {
            return false;
        }
        *self.aliases.borrow_mut().entry(word.to_owned()).or_insert_with(|| {
            self.graph.nodes_by_name(word).iter().any(|node| {
                node.language == Language::Go && node.kind == NodeKind::TypeAlias
                    && is_go_true_alias(node, self.ctx)
            })
        })
    }

    fn type_parameters(&self, id: &str) -> Rc<Vec<String>> {
        if let Some(hit) = self.parameters.borrow().get(id) {
            return Rc::clone(hit);
        }
        let names = self.graph.node_by_id(id).map_or_else(Vec::new, |n| go_type_parameter_names(&n, self.ctx));
        let names = Rc::new(names);
        self.parameters.borrow_mut().insert(id.to_string(), Rc::clone(&names));
        names
    }
}
