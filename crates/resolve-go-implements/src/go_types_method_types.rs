//! `GoTypes::method_types`: the types each method in a Go type's method set is declared with (fork 4fdda779,
//! callback-synthesizer.ts:1355-1383, `methodTypes`).

use std::rc::Rc;

use crate::go_method_types::go_method_types;
use crate::go_types::{GoMethodTypesByName, GoTypes};

impl GoTypes<'_> {
    /// Over the type's `embed_closure`, each method's declarations' types (`go_method_types`); `None` for a name one
    /// of whose signatures does not read, or that a standard-library embedding brings (the table holds no types).
    /// Memoized per type.
    pub(crate) fn method_types(&self, id: &str) -> Rc<GoMethodTypesByName> {
        if let Some(hit) = self.types.borrow().get(id) {
            return Rc::clone(hit);
        }
        let mut types = GoMethodTypesByName::new();
        for t in self.embed_closure(id) {
            for (name, signatures) in &self.own_methods(&t).signatures {
                let entry = types.entry(name.clone()).or_insert_with(|| Some(Vec::new()));
                let Some(known) = entry.as_mut() else {
                    continue;
                };
                match signatures.iter().map(|s| go_method_types(s.as_deref())).collect::<Option<Vec<_>>>() {
                    Some(read) => known.extend(read),
                    None => *entry = None,
                }
            }
            for methods in self.outside.get(&t).map_or(&[][..], |out| &out.stdlib) {
                types.extend(methods.keys().map(|name| (name.clone(), None)));
            }
        }
        let types = Rc::new(types);
        self.types.borrow_mut().insert(id.to_string(), Rc::clone(&types));
        types
    }
}
