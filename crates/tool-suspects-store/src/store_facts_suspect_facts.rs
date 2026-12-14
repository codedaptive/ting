//! `SuspectFacts` for `StoreFacts`: the fork's statements and helpers behind the flags.

use super::{StoreFacts, SuspectFacts};
use shared::{Language, NodeKind};
use std::cell::RefCell;
use store::StoreError;

impl SuspectFacts for StoreFacts<'_> {
    /// Resolve's standard-method names for the language; a language name that does not parse has none.
    fn is_std_method(&self, language: &str, name: &str) -> bool {
        language
            .parse::<Language>()
            .is_ok_and(|language| resolve_standard_methods::is_std_method_name(language, name))
    }

    fn cargo_crate_map(&self) -> Vec<(String, String)> {
        resolve_rust_roots::workspace_crate_map(self.context)
    }

    /// Fork `definitionsStmt`: function and method nodes with this name and language.
    fn definitions(&self, name: &str, language: &str) -> usize {
        let nodes = neutral(&self.error, self.reads.nodes_by_name(name).map_err(StoreError::from));
        nodes
            .iter()
            .filter(|node| node.language.as_str() == language)
            .filter(|node| matches!(node.kind, NodeKind::Function | NodeKind::Method))
            .count()
    }

    /// Fork `importsStmt`: the names of the file's import nodes, in read order.
    fn imports(&self, file: &str) -> Vec<String> {
        let nodes = neutral(&self.error, self.reads.nodes_by_file(file).map_err(StoreError::from));
        nodes.into_iter().filter(|node| node.kind == NodeKind::Import).map(|node| node.name).collect()
    }
}

/// A read's value, or an empty one with its error kept when no earlier error is.
fn neutral<T: Default>(kept: &RefCell<Option<StoreError>>, result: Result<T, StoreError>) -> T {
    result.unwrap_or_else(|error| {
        kept.borrow_mut().get_or_insert(error);
        T::default()
    })
}
