//! Which files are Spring config files (fork 4fdda779 src/resolution/frameworks/java.ts:333-340).

use regex::Regex;
use std::sync::LazyLock;

// java.ts:339. `(?i-u)`: case-insensitive with ASCII `\w`, as the fork's non-Unicode JavaScript regex.
static CONFIG_BASENAME: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i-u)^(application|bootstrap)(-[\w.-]+)?\.(yml|yaml|properties)$").ok()
});

/// Whether the basename of `file` is `application` or `bootstrap`, with an optional `-profile`, and a `.yml`,
/// `.yaml` or `.properties` extension. The basename, not the path, so `src/main/resources` and `src/test/resources`
/// copies both count.
pub(crate) fn is_spring_config_file(file: &str) -> bool {
    let base = file.rsplit('/').next().unwrap_or(file);
    CONFIG_BASENAME.as_ref().is_some_and(|re| re.is_match(base))
}
