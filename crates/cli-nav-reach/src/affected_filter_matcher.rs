//! `affected_filter_matcher`: the `--filter` glob as a predicate over indexed paths
//! (`codegraph.ts:2881-2896` at `4fdda779`).

use ::globset::GlobBuilder;
use ::shared_files::posix_basename;

/// The predicate for `pattern`, matched against the whole project-relative path: a trailing `/` selects
/// everything under that folder; a pattern without `/` matches the file name at any depth; one starting with `/`
/// or `./` is anchored at the project root; any other is matched at any depth (`**/` in front). `*` never crosses
/// a `/`, `**` spans zero or more folders, dotfiles count and `\` escapes, as picomatch with `dot: true,
/// windows: false` reads it. Errs with globset's message for a malformed glob.
pub(super) fn affected_filter_matcher(pattern: &str) -> Result<Box<dyn Fn(&str) -> bool>, String> {
    let mut glob = pattern.trim().to_string();
    if glob.ends_with('/') {
        glob.push_str("**");
    }
    let basename_only = !glob.contains('/');
    if !basename_only {
        let anchored = glob.starts_with('/') || glob.starts_with("./");
        let rooted = glob.strip_prefix('.').filter(|rest| rest.starts_with('/'));
        glob = rooted.unwrap_or(&glob).trim_start_matches('/').to_string();
        if !anchored && !glob.starts_with("**/") {
            glob.insert_str(0, "**/");
        }
    }
    let matcher = GlobBuilder::new(&glob)
        .literal_separator(true)
        .backslash_escape(true)
        .build()
        .map_err(|error| error.to_string())?
        .compile_matcher();
    Ok(if basename_only {
        Box::new(move |path: &str| matcher.is_match(posix_basename(path)))
    } else {
        Box::new(move |path: &str| matcher.is_match(path))
    })
}
