//! `include_ignored_pattern_for`: the `includeIgnored` entry that opts in exactly one repo.

/// The fork's `includeIgnoredPatternFor`: `repo_dir` (root-relative, trailing slash, from
/// `find_unindexed_ignored_repos`) anchored to the root with a leading `/` (a bare `child/` would match every `child/`
/// below too) and its `*` and `[` escaped. A `?` stays a one-character wildcard, as the fork's matcher has no working
/// escape for it.
pub fn include_ignored_pattern_for(repo_dir: &str) -> String {
    let mut pattern = String::from("/");
    for ch in repo_dir.chars() {
        if ch == '*' || ch == '[' {
            pattern.push('\\');
        }
        pattern.push(ch);
    }
    pattern
}
