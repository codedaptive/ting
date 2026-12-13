//! `changed_module_configs`: the config files whose digest moved between two snapshots.

use super::parse_module_config_snapshot::parse_module_config_snapshot;

/// The digest part of an entry: the text before its first `@`, so a stamp alone moves nothing.
fn digest(entry: &str) -> &str {
    entry.split('@').next().unwrap_or_default()
}

/// The keys of the snapshot `now`, sorted, whose digest differs from the one in `was`; a key `was` lacks counts as
/// `absent` there (fork 4fdda779 src/resolution/index.ts:332-339). With no `was` there is nothing to compare, so
/// nothing changed. A `was` without a `Cargo.toml` key predates manifests and compile databases counting and says
/// nothing about them, so keys whose last segment is `Cargo.toml` or `compile_commands.json` are skipped. Keys only in
/// `was` are not listed.
pub fn changed_module_configs(was: Option<&str>, now: &str) -> Vec<String> {
    let Some(was) = was else {
        return Vec::new();
    };
    let was = parse_module_config_snapshot(Some(was));
    let build_files_known = was.contains_key("Cargo.toml");
    parse_module_config_snapshot(Some(now))
        .into_iter()
        .filter(|(rel, _)| {
            build_files_known
                || !matches!(
                    rel.rsplit('/').next(),
                    Some("Cargo.toml" | "compile_commands.json")
                )
        })
        .filter(|(rel, entry)| {
            digest(was.get(rel).map_or("absent", String::as_str)) != digest(entry)
        })
        .map(|(rel, _)| rel)
        .collect()
}
