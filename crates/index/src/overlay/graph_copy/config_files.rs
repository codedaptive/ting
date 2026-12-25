use std::collections::BTreeSet;

const MODULE_CONFIG_NAMES: [&str; 6] =
    ["Cargo.toml", "go.mod", "compile_commands.json", "tsconfig.json", "jsconfig.json", "tsconfig.base.json"];

pub(super) fn config_files<'a>(paths: impl IntoIterator<Item = &'a String>) -> BTreeSet<String> {
    paths
        .into_iter()
        .filter(|path| path.rsplit('/').next().is_some_and(|name| MODULE_CONFIG_NAMES.contains(&name)))
        .cloned()
        .collect()
}
