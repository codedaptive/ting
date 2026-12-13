//! `TsNamed`: what a written TS/JS type stands for in a file.

use shared_model::Node;

/// `ts_named_type`'s answer (fork `tsNamedType`'s `Node | 'outside' | null`, `name-matcher.ts:30551-30556`).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TsNamed {
    /// The class or interface the written name stands for.
    Found(Node),
    /// A type the file imports from a package outside the project that no project file declares: it has no project
    /// method, and a walk up the supertypes skips it without counting it missing.
    Outside,
    /// Nothing found.
    Missing,
}
