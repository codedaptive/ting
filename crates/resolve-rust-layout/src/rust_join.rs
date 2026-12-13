//! `rust_join`: a directory and a name below it.

/// `dir/name`, or `name` alone in the root (`""`): the fork's `rustJoin`.
pub fn rust_join(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_string()
    } else {
        format!("{dir}/{name}")
    }
}
