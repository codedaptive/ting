//! `EffectiveOptions`: the `baseUrl` and `paths` a config ends up with.

/// The `baseUrl`/`paths` of a config once its `extends` chain is folded in. `paths` keeps file order, each pattern with
/// its string targets; `paths_dir` is the directory of the config that declared it: with no `baseUrl` anywhere, tsc
/// anchors the targets there.
#[derive(Debug, Clone, Default)]
pub(super) struct EffectiveOptions {
    pub base_url: Option<String>,
    pub paths: Option<Vec<(String, Vec<String>)>>,
    pub paths_dir: Option<String>,
}
