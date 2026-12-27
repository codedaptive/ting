pub(crate) fn held_children<T>(
    rel: &[u8], held: Vec<T>, left_out: Vec<T>, name: impl Fn(&T) -> &[u8], is_held: impl Fn(&[u8]) -> bool,
) -> Vec<T> {
    let child_is_held = |item: &T| {
        if rel.is_empty() { is_held(name(item)) } else { is_held(&[rel, b"/", name(item)].concat()) }
    };
    let mut children: Vec<T> = held.into_iter().filter(|item| child_is_held(item)).collect();
    children.extend(left_out.into_iter().filter(|item| !child_is_held(item)));
    children
}
