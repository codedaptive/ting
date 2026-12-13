//! One git process the done-9.sh shim saw.

/// A git call: who started it and what it was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitCall {
    /// The base names of the ancestor commands, from the git's parent up.
    pub chain: Vec<String>,
    /// The git arguments.
    pub args: Vec<String>,
}
