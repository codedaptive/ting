//! `normalize_path_filter`: a `files` directory filter in the index's spelling.

/// The fork's normalisation of the `path` filter (#426), so the spellings an agent uses for a directory all match
/// the index's project-relative POSIX paths: backslashes become slashes, leading `/` and `./` runs go (`.//./src`
/// is `src`), `.` alone is the root (empty: no filter), and trailing slashes go. `../x` stays as it is.
pub fn normalize_path_filter(filter: &str) -> String {
    let slashed = filter.replace('\\', "/");
    let mut rest = slashed.as_str();
    loop {
        let after_dot = rest.strip_prefix('.').unwrap_or(rest);
        let after_slashes = after_dot.trim_start_matches('/');
        if after_slashes.len() == after_dot.len() {
            break;
        }
        rest = after_slashes;
    }
    if rest == "." {
        return String::new();
    }
    rest.trim_end_matches('/').to_string()
}
