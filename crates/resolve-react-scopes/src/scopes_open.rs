//! `Scopes::open`: a new scope over another (4fdda779 frameworks/react.ts:1640, `new Map(outer)`).

use resolve_react_bindings::ScopeId;
use crate::scopes::Scopes;

impl Scopes {
    /// A new scope holding what `from` holds, or nothing.
    pub fn open(&mut self, from: Option<ScopeId>) -> ScopeId {
        let names = from.map(|id| self.0[id].clone()).unwrap_or_default();
        self.0.push(names);
        self.0.len() - 1
    }
}
