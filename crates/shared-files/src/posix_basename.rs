//! `posix_basename`: Node's `path.posix.basename(p)`. Shared because the search scorers (tools) and `is_test_path`
//! both read file names this way: one copy, here.

/// The last `/`-separated segment of `path`, trailing slashes ignored; empty for `/` or an empty path.
pub fn posix_basename(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    match trimmed.rfind('/') {
        Some(i) => &trimmed[i + 1..],
        None => trimmed,
    }
}
