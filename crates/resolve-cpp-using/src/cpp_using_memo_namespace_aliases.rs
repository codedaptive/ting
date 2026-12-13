//! `CppUsingMemo::namespace_aliases`.

use std::collections::HashMap;
use std::rc::Rc;

use crate::cpp_namespace_aliases::cpp_namespace_aliases;
use crate::cpp_using_memo::CppUsingMemo;
use resolve_base_model::context::ResolutionContext;

impl CppUsingMemo {
    /// `cpp_namespace_aliases(ctx)`, read on the first ask and kept.
    pub fn namespace_aliases(&self, ctx: &dyn ResolutionContext) -> Rc<HashMap<String, String>> {
        if let Some(hit) = self.namespace_aliases.borrow().as_ref() {
            return Rc::clone(hit);
        }
        let found = Rc::new(cpp_namespace_aliases(ctx));
        *self.namespace_aliases.borrow_mut() = Some(Rc::clone(&found));
        found
    }
}
