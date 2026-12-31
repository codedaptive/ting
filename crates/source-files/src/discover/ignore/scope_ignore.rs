use std::collections::HashSet;

use ::shared::GitignoreRules;
use crate::discover::DefaultIgnore;

pub struct ScopeIgnore {
    pub(in crate::discover) root_matcher: DefaultIgnore,
    pub(in crate::discover) embedded: Vec<(String, DefaultIgnore)>,
    pub(in crate::discover) defaults: DefaultIgnore,
    pub(in crate::discover) exclude: Option<GitignoreRules>,
    pub(in crate::discover) include: Option<GitignoreRules>,
    pub(in crate::discover) include_roots: Vec<String>,
    pub(in crate::discover) git_ignored_dirs: HashSet<String>,
}
