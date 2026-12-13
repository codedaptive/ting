//! `Loaded`: a value a lazy loader hands over, as far as its source says (4fdda779 frameworks/react.ts:1517-1528).

use resolve_react_bindings::ScopeId;

/// The module an `import('./x')` loads, one export of it, a name of the declaring file, an object literal (read in
/// the scope it is written in), or the array a `Promise.all([…])` resolves to.
#[derive(Clone, Debug, PartialEq)]
pub enum Loaded {
    Module { spec: String },
    Export { spec: String, name: String },
    Name { name: String },
    Object { text: String, scope: ScopeId },
    Array { items: Vec<Option<Loaded>> },
}
