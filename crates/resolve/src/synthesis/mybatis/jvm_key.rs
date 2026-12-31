use ::shared::{Language, Node, NodeKind};

pub(super) fn jvm_key(method: &Node) -> Option<(&str, &str)> {
    if method.kind != NodeKind::Method || !matches!(method.language, Language::Java | Language::Kotlin) {
        return None;
    }
    let mut parts = method.qualified_name.rsplit("::");
    let id = parts.next()?;
    let class = parts.next()?;
    (!class.is_empty() && !id.is_empty()).then_some((class, id))
}
