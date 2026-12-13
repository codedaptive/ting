//! `DefaultIgnore::ignores`: one root-relative path against the defaults and the project's root rules.

use super::build_output_folder_under_src::build_output_folder_under_src;
use super::default_ignore::DefaultIgnore;

impl DefaultIgnore {
    /// Whether `rel` (root-relative, `/`-separated, a trailing `/` for a directory) is out of scope: the rules ignore
    /// it, or it is build output in a `build` folder below `src/` (the fork's `excludeBuildOutputUnderSrc`). The
    /// project's own rules come first there: a file they re-include, or a folder they re-include from the `build`
    /// folder down (`!src/build/`, the documented opt-in), keeps every type.
    pub fn ignores(&self, rel: &str) -> bool {
        if self.rules.ignores(rel) {
            return true;
        }
        let Some(folder) = build_output_folder_under_src(rel) else {
            return false;
        };
        let Some(project_rules) = &self.project_rules else {
            return true;
        };
        // The file, then each folder above it up to the `build` folder.
        let mut end = rel.len();
        while end >= folder.len() {
            if project_rules.unignores(&rel[..end]) {
                return false;
            }
            end = match end
                .checked_sub(2)
                .and_then(|from| rel.as_bytes()[..=from].iter().rposition(|&b| b == b'/'))
            {
                Some(slash) => slash + 1,
                None => 0,
            };
        }
        true
    }
}
