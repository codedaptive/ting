//! `ScalaImports`: what a Scala file's imports bring into scope.

use std::collections::HashSet;

/// What a Scala file imports (fork `scalaImportsOf`, `name-matcher.ts:7900-7924`). Built by `ScalaImports::read`.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct ScalaImports {
    /// The objects imported wholesale (`import a.b.Obj._`, `.*`, `{_}`), by simple name, in the order written.
    pub(crate) owners: Vec<String>,
    /// The members imported one by one, as `Obj.x` (`import a.b.Obj.{x, y => z}` gives `Obj.x` and `Obj.y`).
    pub(crate) members: HashSet<String>,
    /// The imports rooted at a value the file declares (`import builder._`, whose type the file does not say), by
    /// the simple name imported through.
    pub(crate) values: HashSet<String>,
}
