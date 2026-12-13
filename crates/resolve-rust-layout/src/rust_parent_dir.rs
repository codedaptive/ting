//! `rust_parent_dir`: the directory part of a project path.

/// Everything before the last `/` of `p` (`""` for none): the fork's `rustParentDir`.
pub fn rust_parent_dir(p: &str) -> &str {
    p.rfind('/').map_or("", |i| &p[..i])
}
