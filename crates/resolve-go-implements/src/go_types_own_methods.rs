//! `GoTypes::own_methods`: a Go type's own methods with their signatures (fork 4fdda779,
//! callback-synthesizer.ts:1160-1184).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use ::shared_model::{EdgeKind, NodeKind};

use resolve_go_standard::go_method_key;
use crate::go_types::GoTypes;

/// The methods a type declares, by `go_method_key`, and each key's stored signatures in `contains` edge order.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct GoOwnMethods {
    pub(crate) names: HashSet<String>,
    pub(crate) signatures: HashMap<String, Vec<Option<String>>>,
}

impl GoTypes<'_> {
    /// The `Method` nodes the type `contains`, read once per type: an embedded base is read once, however many types
    /// embed it.
    pub(crate) fn own_methods(&self, id: &str) -> Rc<GoOwnMethods> {
        if let Some(hit) = self.own.borrow().get(id) {
            return Rc::clone(hit);
        }
        let mut own = GoOwnMethods::default();
        for edge in self.graph.edges_out(id, &[EdgeKind::Contains]) {
            let Some(method) = self.graph.node_by_id(&edge.target).filter(|n| n.kind == NodeKind::Method) else {
                continue;
            };
            let key = go_method_key(&method);
            own.names.insert(key.clone());
            own.signatures.entry(key).or_default().push(method.signature);
        }
        let own = Rc::new(own);
        self.own.borrow_mut().insert(id.to_string(), Rc::clone(&own));
        own
    }
}
