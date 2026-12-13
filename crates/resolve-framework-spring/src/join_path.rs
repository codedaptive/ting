//! Joining a class-level prefix and a method path (fork 4fdda779 src/resolution/frameworks/java.ts:561-565).

/// `prefix` and `sub` with their outer slashes removed, empty parts dropped, joined by `/` under a leading `/`.
pub(crate) fn join_path(prefix: &str, sub: &str) -> String {
    let parts: Vec<&str> = [prefix, sub]
        .iter()
        .map(|part| part.trim_matches('/'))
        .filter(|part| !part.is_empty())
        .collect();
    format!("/{}", parts.join("/"))
}
