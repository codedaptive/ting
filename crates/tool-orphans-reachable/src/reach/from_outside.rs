//! `from_outside`: whether a reach answer's caller may sit outside what the asker's folder holds (server spec
//! rule 60, `from_outside`).

use super::FolderShape;

/// True when one of rule 60's conditions holds: `runtime_or_external` (the symbol is an entry point, or implements a
/// member outside the index); the folder is sparse with no base, so a caller in a path it does not hold cannot be
/// ruled out (rule 3); the folder has a base and `use_not_held` (a use sits in a path the folder does not hold,
/// which the base answers for, rule 11); or `crosses_unit` (a use sits in another workspace unit than the symbol: a
/// Cargo crate of the Rust resolver's crate graph or a package of the JavaScript workspace, `crosses_unit`).
pub fn from_outside(shape: &FolderShape, use_not_held: bool, crosses_unit: bool, runtime_or_external: bool) -> bool {
    runtime_or_external || crosses_unit || (shape.sparse && !shape.has_base) || (shape.has_base && use_not_held)
}
