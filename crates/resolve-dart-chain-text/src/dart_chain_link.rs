//! `DartChainLink`: one link of a Dart chain.

/// A link of a Dart chain (fork `DartChainLink`, `name-matcher.ts:5427`): `.name`, `.name<…>(…)` (`call`, with the
/// type arguments written), or a subscript `[…]` (`index`, with no name).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DartChainLink {
    pub name: String,
    pub type_args: Vec<String>,
    pub call: bool,
    pub index: bool,
}
