//! `CsharpNamespaceScope`: the namespaces a C# file runs in and imports.

use std::collections::{HashMap, HashSet};

/// What `csharp_namespace_scope_of` finds for one file (fork `name-matcher.ts:8052`'s result).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CsharpNamespaceScope {
    /// Its `namespace` declarations, in file order.
    pub namespaces: Vec<String>,
    /// The namespaces it imports: its own `using X;`, its project's and the global ones.
    pub usings: HashSet<String>,
    /// Its `using Alias = A.B.Type;`, alias to target, the last one written winning.
    pub aliases: HashMap<String, String>,
}
