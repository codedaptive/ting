pub(super) fn statement_key(qualified_name: &str) -> Option<(&str, &str)> {
    let (namespace, id) = qualified_name.rsplit_once("::")?;
    if namespace.is_empty() || id.is_empty() {
        return None;
    }
    let class_name = namespace.rsplit_once('.').map_or(namespace, |(_, class)| class);
    Some((class_name, id))
}
