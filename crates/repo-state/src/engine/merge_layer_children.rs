use ::shared::{held_children, EntryKind};

pub(super) fn merge_layer_children<T>(
    rel: &str,
    disk: Vec<T>,
    commit: Vec<T>,
    name: impl Fn(&T) -> (&str, EntryKind),
    is_held: impl Fn(&str) -> bool,
) -> Vec<T> {
    let keyed = |items: Vec<T>| {
        items
            .into_iter()
            .map(|item| {
                let (name, kind) = name(&item);
                let mut key = name.to_owned();
                if kind == EntryKind::Directory {
                    key.push('/');
                }
                (key, item)
            })
            .collect()
    };
    held_children(
        rel.as_bytes(),
        keyed(disk),
        keyed(commit),
        |(key, _): &(String, T)| key.as_bytes(),
        |child| is_held(&String::from_utf8_lossy(child)),
    )
    .into_iter()
    .map(|(_, item)| item)
    .collect()
}
