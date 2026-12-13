//! `VbTypesNamed`: the project types a written type name means, and whether they are more than one type.

use shared_model::Node;

/// The project types a type name written at a site means: the written file's first, and `ambiguous` when they are
/// different types (fork `typesNamedAt`'s result, vbnet-receivers.ts:816).
#[derive(Clone, Debug, Default)]
pub struct VbTypesNamed {
    pub owners: Vec<Node>,
    pub ambiguous: bool,
}
