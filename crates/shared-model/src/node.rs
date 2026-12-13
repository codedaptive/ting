//! `Node`: a code symbol in the knowledge graph.

use serde::{Deserialize, Serialize};

use super::language::Language;
use super::node_kind::NodeKind;
use super::visibility::Visibility;

/// A node in the knowledge graph: one code symbol. Optional fields stay `None` where the language or symbol has
/// nothing to say; that is different from `Some(false)`, as in CodeGraph. Lines are 1-indexed, columns 0-indexed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Node {
    /// Unique identifier (hash of file path and qualified name).
    pub id: String,
    /// What kind of code element this is.
    pub kind: NodeKind,
    /// Simple name, e.g. `calculateTotal`.
    pub name: String,
    /// Fully qualified name, e.g. `src/utils.ts::MathHelper.calculateTotal`.
    pub qualified_name: String,
    /// File path relative to the project root.
    pub file_path: String,
    /// Programming language.
    pub language: Language,
    /// Starting line (1-indexed).
    pub start_line: u32,
    /// Ending line (1-indexed).
    pub end_line: u32,
    /// Starting column (0-indexed).
    pub start_column: u32,
    /// Ending column (0-indexed).
    pub end_column: u32,
    /// Documentation string, if present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub docstring: Option<String>,
    /// Function or method signature.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// Visibility modifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<Visibility>,
    /// Whether the symbol is exported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_exported: Option<bool>,
    /// Whether the symbol is async.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_async: Option<bool>,
    /// Whether the symbol is static.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_static: Option<bool>,
    /// Whether the symbol is abstract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_abstract: Option<bool>,
    /// Decorators or annotations applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decorators: Option<Vec<String>>,
    /// Generic type parameters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_parameters: Option<Vec<String>>,
    /// Normalized return type name of a function or method (the bare class name, smart-pointer pointee unwrapped);
    /// captured for C and C++ so resolution can type a chained receiver (`Foo::instance().bar()`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_type: Option<String>,
    /// When the node was last updated (milliseconds since the epoch).
    pub updated_at: i64,
}
