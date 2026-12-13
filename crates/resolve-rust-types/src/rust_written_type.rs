//! `RustWrittenType`: type text with the lexical site that gives its names meaning.

use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct RustWrittenType {
    pub text: String,
    pub file: String,
    pub at: usize,
    pub self_ty: Option<String>,
    pub generics: Option<String>,
    pub wrappers: Vec<String>,
    pub opaque: Vec<String>,
    /// A declaration's parameters mapped to bounds read in the enclosing impl.
    pub bounds: HashMap<String, RustWrittenType>,
}
