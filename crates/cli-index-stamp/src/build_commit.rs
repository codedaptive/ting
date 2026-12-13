/// How many characters of the head commit the stamp keeps: the `git rev-parse --short=12` form.
const SHORT_LEN: usize = 12;

/// The commit to stamp: `env` (the release build's own name for its commit) when non-empty, else the first 12
/// characters of `head` (all of it when shorter) when non-empty, else "unknown".
pub fn build_commit(env: Option<&str>, head: Option<&str>) -> String {
    if let Some(env) = env.filter(|env| !env.is_empty()) {
        return env.to_string();
    }
    head.filter(|head| !head.is_empty())
        .map_or_else(|| "unknown".to_string(), |head| head.chars().take(SHORT_LEN).collect())
}
