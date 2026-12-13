//! `is_ruby_namespace`: whether a node is a Ruby class or module.

use shared_model::{Language, Node, NodeKind};

/// Whether `n` is a Ruby class or module (fork `isRubyNamespace`, `name-matcher.ts:9022-9024`).
pub(crate) fn is_ruby_namespace(n: &Node) -> bool {
    n.language == Language::Ruby && matches!(n.kind, NodeKind::Class | NodeKind::Module)
}
