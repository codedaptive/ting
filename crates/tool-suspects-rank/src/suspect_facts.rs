//! `SuspectFacts`: what the ranking asks of the index and the project, beyond the candidate rows.

/// The facts behind the flags. `rank_suspects` caches the crate map, definitions and imports answers for the
/// length of one call, as the fork does.
pub trait SuspectFacts {
    /// Whether `name` is a standard-library method name in `language` (fork `options.isStdMethod`).
    fn is_std_method(&self, language: &str, name: &str) -> bool;
    /// The Cargo workspace's `(crate or package name, member directory)` entries (fork `getCargoWorkspaceCrateMap`);
    /// empty when the project has no root workspace.
    fn cargo_crate_map(&self) -> Vec<(String, String)>;
    /// How many function and method nodes have this name and language.
    fn definitions(&self, name: &str, language: &str) -> usize;
    /// The names of the `import` nodes in `file`.
    fn imports(&self, file: &str) -> Vec<String>;
}
