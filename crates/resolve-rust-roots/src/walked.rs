//! `Walked`: where a module path walks to.

use crate::rust_module::RustModule;

/// What the segments of a module path walk to (the fork's `RustModule | 'outside'`); a step that finds no module the
/// project holds is `None` around it.
#[derive(Debug, Clone, PartialEq)]
pub enum Walked {
    /// A module the project holds.
    Module(RustModule),
    /// The standard library or another crate from outside the project.
    Outside,
}
