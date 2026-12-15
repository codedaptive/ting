use ::kernel::ids::node_id;
use std::collections::HashSet;

/// The qualified name of a method written `receiver::name` inside the namespaces `prefix` (outermost first, each as
/// written), as the walker composes an out-of-line definition's: the receiver is anchored at the first namespace
/// its first segment re-spells, the namespaces from there on dropped.
pub(crate) fn compose_qualified_name(prefix: &[String], receiver: &str, name: &str) -> String {
    let base = format!("{receiver}::{name}");
    let first = receiver.split("::").next().unwrap_or(receiver);
    let kept = match prefix.iter().position(|p| p == first) {
        Some(anchor) => &prefix[..anchor],
        None => prefix,
    };
    if kept.is_empty() {
        base
    } else {
        format!("{}::{base}", kept.join("::"))
    }
}

/// The id of a method named `name` at `line` and `column` of `file_path`: the plain node id, or with `:column`
/// when that is taken, or with `:column:k` (k from 1) until one is free. The id is added to `taken`.
pub(crate) fn macro_method_id(file_path: &str, name: &str, line: u32, column: u32, taken: &mut HashSet<String>) -> String {
    let base = node_id(file_path, "method", name, line);
    let mut id = base.clone();
    if taken.contains(&id) {
        id = format!("{base}:{column}");
    }
    let mut k = 1;
    while taken.contains(&id) {
        id = format!("{base}:{column}:{k}");
        k += 1;
    }
    taken.insert(id.clone());
    id
}
