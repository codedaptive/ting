//! `is_test_code`: whether a node is test code; the fork's test-code.ts `isTestCode` (4fdda779).

use ::shared_files::is_test_file;
use ::shared_model::{Language, Node};

use super::in_cfg_test_module::in_cfg_test_module;
use super::is_test_scope::is_test_scope;

/// `node` is test code: it is in a test file, its qualified name has a test scope, or it is Rust inside a
/// test-`cfg` module of `source`. `source` is the node's file, passed when the caller has it read; without it a
/// Rust node's enclosing module is not looked at.
pub fn is_test_code(node: &Node, source: Option<&str>) -> bool {
    if is_test_file(&node.file_path) {
        return true;
    }
    if !node.qualified_name.is_empty() && is_test_scope(&node.qualified_name) {
        return true;
    }
    matches!(node.language, Language::Rust)
        && source.is_some_and(|source| in_cfg_test_module(source, node.start_line))
}
