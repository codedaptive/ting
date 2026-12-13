//! `Scopes::name_value`: what a name holds in a loader (4fdda779 frameworks/react.ts:1870-1873, `nameValue`).

use crate::loaded::Loaded;
use resolve_react_bindings::ScopeId;
use crate::scopes::Scopes;

impl Scopes {
    /// What a name holds in a loader: what it binds there, or else a name of the declaring file.
    pub fn name_value(&self, name: &str, scope: ScopeId) -> Option<Loaded> {
        match self.0[scope].get(name) {
            Some(bound) => bound.clone(),
            None => Some(Loaded::Name {
                name: name.to_string(),
            }),
        }
    }
}
