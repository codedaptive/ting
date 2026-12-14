//! A C-family type's References to its members' types say who holds what, not where the code
//! goes: a class reaching everything through its members would pull a flow's rank and its file
//! budget away from the code on the flow.
use crate::is_type_kind;
use ::shared_model::{EdgeKind, Language, Node};
pub fn is_c_member_type_edge(source: &Node, kind: EdgeKind) -> bool {
    kind == EdgeKind::References
        && matches!(source.language, Language::C | Language::Cpp | Language::Objc)
        && is_type_kind(source.kind)
}
