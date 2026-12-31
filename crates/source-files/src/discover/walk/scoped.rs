use std::path::{Path, PathBuf};

use crate::discover::{relative_path, DefaultIgnore};
use ::shared::GitignoreRules;

pub(super) enum Scoped {
    Default(PathBuf, DefaultIgnore),
    Rules(PathBuf, GitignoreRules),
}

impl Scoped {
    pub(super) fn is_ignored(full: &Path, is_dir: bool, matchers: &[Scoped]) -> bool {
        matchers.iter().any(|scoped| {
            let (dir, ignores): (&Path, &dyn Fn(&str) -> bool) = match scoped {
                Scoped::Default(dir, ig) => (dir, &|rel| ig.ignores(rel)),
                Scoped::Rules(dir, rules) => (dir, &|rel| rules.ignores(rel)),
            };
            relative_path(dir, full).is_some_and(|rel| ignores(&if is_dir { format!("{rel}/") } else { rel }))
        })
    }
}
