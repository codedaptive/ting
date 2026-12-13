/// The allowlisted git variables, by name. Only whether each is set is ever reported, never its value.
const GIT_ENV_NAMES: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_CEILING_DIRECTORIES",
    "GIT_DISCOVERY_ACROSS_FILESYSTEM",
    "GIT_NAMESPACE",
    "GIT_CONFIG",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "GIT_CONFIG_GLOBAL",
    "GIT_CONFIG_SYSTEM",
    "GIT_CONFIG_NOSYSTEM",
];

/// Presence of each allowlisted name, plus separate presence flags for numbered config keys and values.
pub(super) fn git_env_presence() -> String {
    let named = GIT_ENV_NAMES.iter().map(|name| format!("{name}={}", std::env::var_os(name).is_some()));
    let numbered = ["GIT_CONFIG_KEY_", "GIT_CONFIG_VALUE_"].into_iter().map(|prefix| {
        let present = std::env::vars_os().any(|(name, _)| is_numbered(&name.to_string_lossy(), prefix));
        format!("{prefix}<n>={present}")
    });
    named.chain(numbered).collect::<Vec<_>>().join(" ")
}

pub(super) fn is_numbered(name: &str, prefix: &str) -> bool {
    name.strip_prefix(prefix).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}
