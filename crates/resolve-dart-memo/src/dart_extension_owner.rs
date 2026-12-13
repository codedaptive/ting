//! `DartExtensionOwner`: the extension a Dart member is declared in.

/// The extension declaring a Dart member (fork `DartExtensionOwner`, `name-matcher.ts:6239`): the simple names of
/// the types it is `on`, whether it is named, and whether it is `on` a type parameter of its own (`extension
/// ObjectX<T> on T`, which every type has).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DartExtensionOwner {
    pub on: Vec<String>,
    pub named: bool,
    pub universal: bool,
}
