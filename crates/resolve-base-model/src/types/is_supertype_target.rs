//! `is_supertype_target`: may an `extends`/`implements` edge target this node?

use ::shared_model::Language;
use ::shared_model::Node;

/// Node kinds an inheritance edge may target, kept wide on purpose: `type_alias` (TS `implements Alias`), `component`
/// (a framework component stands in for a class), `module`/`namespace` (Ruby `include`, Erlang behaviours).
/// Everything omitted can never be a supertype in any supported language. Scala singleton objects (`module`) are
/// values, not inheritable.
pub fn is_supertype_target(node: &Node) -> bool {
    use ::shared_model::node_kind::NodeKind::*;
    let kind_ok = matches!(
        node.kind,
        Class
            | Struct
            | Interface
            | Trait
            | Protocol
            | Enum
            | Union
            | TypeAlias
            | Component
            | Module
            | Namespace
    );
    kind_ok && !(node.language == Language::Scala && node.kind == Module)
}
