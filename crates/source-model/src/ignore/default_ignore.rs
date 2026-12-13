//! `DefaultIgnore`: the built-in defaults merged with a repo's own root ignore rules.

use shared_files::GitignoreRules;

/// The fork's `buildDefaultIgnore` matcher (built by `build_default_ignore`): the built-in defaults plus the root
/// `.gitignore`, `.git/info/exclude` and `core.excludesFile`, with the build-output-under-`src` rule on top. A
/// matcher of the defaults alone (inside embedded repos, whose own git already applied their rules) has no
/// `project_rules`.
pub struct DefaultIgnore {
    /// The defaults followed by the project's rules, so a project negation (`!vendor/`) wins over a default.
    pub(crate) rules: GitignoreRules,
    /// The project's rules alone: a file or folder they re-include keeps every type in a `build` folder below `src`.
    pub(crate) project_rules: Option<GitignoreRules>,
}
