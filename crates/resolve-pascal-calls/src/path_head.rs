//! `PathHead`: what the first link of a dotted Pascal name is.

use shared_model::Node;

/// A value of a known class (`type_node`), the class itself (`class_ref`), or a unit's file (`unit_file`); a value
/// whose class the project does not declare has neither (the fork's `{type, classRef, unitFile}`,
/// pascal-scope.ts:577).
#[derive(Debug, Clone, PartialEq)]
pub struct PathHead {
    pub type_node: Option<Node>,
    pub class_ref: bool,
    pub unit_file: Option<String>,
}
