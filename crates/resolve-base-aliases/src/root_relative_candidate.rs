//! `root_relative_candidate`: an alias candidate kept inside the project, re-rooted when it climbs out and back in.

use std::path::Path;

use super::lexical_root_relative::lexical_root_relative;
use resolve_base_paths::escapes_root;

/// `joined` (a candidate joined onto the base URL) as a project-relative path, or None when it leaves the project.
/// A candidate that does not escape is returned unchanged. One that starts with `../` is resolved against `root` and
/// made project-relative again, the way the fork takes `path.relative(projectRoot, path.resolve(baseUrl, filled))`
/// before its escape check (fork 4fdda779 `src/resolution/path-aliases.ts:390-395`, and `:416` for baseUrl): a
/// target like `../repo/src` under the root `/tmp/repo` is `src`. It is kept only if it no longer escapes; with no
/// `root` an escaping candidate is None.
pub(super) fn root_relative_candidate(joined: &str, root: Option<&Path>) -> Option<String> {
    if !escapes_root(joined) {
        return Some(joined.to_string());
    }
    let root = root?;
    let rerooted = lexical_root_relative(root, &root.join(joined))?;
    (!escapes_root(&rerooted)).then_some(rerooted)
}
