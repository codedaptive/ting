//! `GoTypes::types_fit`: whether a Go type declares each of an interface's methods with its types (fork 4fdda779,
//! callback-synthesizer.ts:1384-1415, `aliases`, `typeParameters` and `typesFit`).

use std::collections::HashSet;
use std::rc::Rc;

use ::shared_model::{Node, NodeKind};

use crate::go_type_parameter_names::go_type_parameter_names;
use crate::go_types::GoTypes;
use crate::is_go_true_alias::is_go_true_alias;

impl GoTypes<'_> {
    /// Whether, for each of the interface's methods whose types read (`method_types`) and that `s` declares with
    /// readable types, some wanted declaration fits some declaration of `s`: one at another count (a gRPC server
    /// `wanted_arities` lets through), or one whose types are each the wanted type. Two types are the same when
    /// equal or when either is open: unread, or with a word (split on ASCII non-word characters) naming a true alias
    /// among the implementers or a type parameter of `s`, the interface or a type either embeds.
    pub(crate) fn types_fit(&self, s: &Node, iface: &Node) -> bool {
        let aliases = self.aliases.get_or_init(|| {
            let true_alias = |n: &&Node| n.kind == NodeKind::TypeAlias && is_go_true_alias(n, self.ctx);
            self.implementers.iter().filter(true_alias).map(|n| n.name.clone()).collect()
        });
        let mut closure = self.embed_closure(&s.id);
        closure.extend(self.embed_closure(&iface.id));
        let parameters: HashSet<String> = closure.iter().flat_map(|t| self.type_parameters(t).to_vec()).collect();
        let open = |written: &Option<String>| {
            written.as_ref().is_none_or(|t| {
                t.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .any(|word| aliases.contains(word) || parameters.contains(word))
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

    /// The type parameters `id`'s declaration lists (`go_type_parameter_names`), none for an id with no node.
    /// Memoized per type.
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
