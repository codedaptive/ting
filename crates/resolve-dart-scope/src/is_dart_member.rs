//! `is_dart_member`: is a node a member of a Dart type?

use shared_model::Node;
use shared_model::NodeKind;

/// Whether `n` is a member of a type (fork `isDartMember`, `name-matcher.ts:5175-5177`): a method, or an abstract
/// member written without a body, which is extracted as a `function` owned by the type.
pub fn is_dart_member(n: &Node) -> bool {
    n.kind == NodeKind::Method || (n.kind == NodeKind::Function && n.qualified_name.contains("::"))
}
