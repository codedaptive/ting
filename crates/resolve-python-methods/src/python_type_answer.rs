//! What one piece of Python attribute-type evidence comes to.

use shared_model::Node;

/// A project class, a runtime type, or unknown/contested (fork `PythonTypeAnswer`, name-matcher.ts:28537-28538,
/// `Node | 'runtime' | null`).
#[derive(Debug, Clone, PartialEq)]
pub enum PythonTypeAnswer {
    /// The project class the value is an instance of.
    Class(Node),
    /// A builtin or a type from outside the project: none of its methods is the project's.
    Runtime,
    /// Nothing usable, or answers that disagree.
    Unknown,
}
