//! `GoDecl`: one name a Go function body declares.

use crate::go_decl_kind::GoDeclKind;
use crate::go_decl_value::GoDeclValue;

/// A declared name (fork `GoDecl`, `src/resolution/name-matcher.ts:3319-3340`). Offsets are bytes into the blanked
/// source.
#[derive(Clone, Debug)]
pub struct GoDecl {
    /// Offset of the declared name.
    pub at: usize,
    pub kind: GoDeclKind,
    /// For a parameter: the offset of its function body's `{`.
    pub body: Option<usize>,
    /// The declared type as written, when the declaration writes one (`pkg.T`, `*Thing`).
    pub type_: Option<String>,
    /// The package a `:=` takes its value from: `clocktesting` in `c := clocktesting.NewFakeClock()`.
    pub from: Option<String>,
    /// The function of the file's own package a `:=` takes its value from: `newStore` in `s := newStore(x)`.
    pub callee: Option<String>,
    /// Where a `:=`'s values, or those of a `var` that writes no type, start, and this name's place among them.
    pub value: Option<GoDeclValue>,
}
