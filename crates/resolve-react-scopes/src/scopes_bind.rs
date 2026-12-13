//! `Scopes::bind`: a name bound in one scope (4fdda779 frameworks/react.ts:1893, `scope.set`).

use crate::loaded::Loaded;
use resolve_react_bindings::ScopeId;
use crate::scopes::Scopes;

impl Scopes {
    /// Bind `name` in `scope` to `value`, replacing what it held there.
    pub fn bind(&mut self, scope: ScopeId, name: &str, value: Option<Loaded>) {
        self.0[scope].insert(name.to_string(), value);
    }
}
