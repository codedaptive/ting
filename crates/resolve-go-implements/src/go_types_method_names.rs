//! `GoTypes::method_names`: a Go type's method set with what embedding brings in (fork 4fdda779,
//! callback-synthesizer.ts:1242-1257, `methodNames`).

use std::collections::HashSet;

use crate::go_method_names::GoMethodNames;
use crate::go_types::GoTypes;

impl GoTypes<'_> {
    /// The type's own methods, plus, over its `embed_closure`, each embedded type's own methods, the
    /// standard-library methods each embeds from outside and the opaque outside types each embeds. A type embedding
    /// nothing has its own set alone (`composite` false).
    pub(crate) fn method_names(&self, id: &str) -> GoMethodNames {
        let types = self.embed_closure(id);
        if types.len() == 1 && !self.outside.contains_key(id) {
            let methods = self.own_methods(id).names.clone();
            return GoMethodNames { methods, opaque: HashSet::new(), composite: false };
        }
        let mut names = GoMethodNames { methods: HashSet::new(), opaque: HashSet::new(), composite: true };
        for t in &types {
            names.methods.extend(self.own_methods(t).names.iter().cloned());
            let Some(out) = self.outside.get(t) else {
                continue;
            };
            names.methods.extend(out.stdlib.iter().flat_map(|known| known.keys().cloned()));
            names.opaque.extend(out.opaque.iter().cloned());
        }
        names
    }
}
