//! `GoTypes::method_arities`: the arities each method in a Go type's method set is declared with (fork 4fdda779,
//! callback-synthesizer.ts:1273-1309, `methodArities`).

use std::collections::HashSet;
use std::rc::Rc;
use crate::go_signature_parts::go_signature_arity;
use crate::go_types::{GoArities, GoTypes};
use crate::go_grpc_server_arity::go_grpc_server_arity;

impl GoTypes<'_> {
    /// Over the type's `embed_closure`, each method's `params/results` arities (`go_signature_arity`), the
    /// standard-library table's for a method an outside embedding brings; `None` for a name one of whose own
    /// signatures does not read, which stays `None`. Memoized per type.
    pub(crate) fn method_arities(&self, id: &str) -> Rc<GoArities> {
        if let Some(hit) = self.arities.borrow().get(id) {
            return Rc::clone(hit);
        }
        let mut arities = GoArities::new();
        for t in self.embed_closure(id) {
            for (name, signatures) in &self.own_methods(&t).signatures {
                let entry = arities.entry(name.clone()).or_insert_with(|| Some(HashSet::new()));
                let Some(known) = entry.as_mut() else {
                    continue;
                };
                match signatures.iter().map(|s| go_signature_arity(s.as_deref())).collect::<Option<Vec<_>>>() {
                    Some(read) => known.extend(read),
                    None => *entry = None,
                }
            }
            for methods in self.outside.get(&t).map_or(&[][..], |out| &out.stdlib) {
                for (name, arity) in methods {
                    if let Some(known) = arities.entry(name.clone()).or_insert_with(|| Some(HashSet::new())) {
                        known.insert(arity.clone());
                    }
                }
            }
        }
        let arities = Rc::new(arities);
        self.arities.borrow_mut().insert(id.to_string(), Rc::clone(&arities));
        arities
    }
}

impl GoTypes<'_> {
    /// The interface's own `method_arities`, each method its declarations in the interface's `embed_closure` name
    /// also taking the arity a gRPC server implements it with (`go_grpc_server_arity`), so the structs serving a
    /// client interface's service stay linked. When one of those signatures is no gRPC client's, the interface's own
    /// arities alone. A method only a standard-library embedding asks for keeps the table's arity.
    pub(crate) fn wanted_arities(&self, iface_id: &str) -> GoArities {
        let own = self.method_arities(iface_id);
        let mut wanted = GoArities::new();
        for t in self.embed_closure(iface_id) {
            for (name, signatures) in &self.own_methods(&t).signatures {
                let arities = wanted
                    .entry(name.clone())
                    .or_insert_with(|| Some(own.get(name).cloned().flatten().unwrap_or_default()))
                    .get_or_insert_with(HashSet::new);
                for signature in signatures {
                    let Some(served) = go_grpc_server_arity(signature.as_deref()) else {
                        return GoArities::clone(&own);
                    };
                    arities.insert(served);
                }
            }
        }
        for (name, arities) in own.iter() {
            wanted.entry(name.clone()).or_insert_with(|| arities.clone());
        }
        wanted
    }
}
