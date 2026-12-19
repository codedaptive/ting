//! Resolve: linking calls, imports and inheritance to their definitions.
//!
//! The framework over an in-memory graph: `types` (the resolver's types), `context` (the read
//! interface the resolvers call, and its in-memory implementation), and `driver`. The `::resolve`
//! crate supplies `name_match` and the resolution drivers, including `store_driver`, which resolves
//! pending references batch by batch and writes the outcome back: the core of the fork's
//! `resolveAndPersistBatched`.
//! ES-module import resolution includes `import_text`, `path_aliases`, `workspace_packages`,
//! `project_config`, `import_path` and `import_resolver`. Over the index database, `store_context`
//! supplies the read interface over the store and the project root on disk. The resolver guide
//! (docs/lanes/resolve.md) maps the resolvers to the fork. `module_config` snapshots the
//! module-config files so a sync can tell which config edits move imports. `cargo_manifest` reads
//! Cargo manifests: their dependencies, targets and the workspace's crate map. `python` reads
//! Python source for the resolvers: a file at module scope, how a dotted reference binds its
//! receiver, and the imports in scope at a reference. `object_literal` reads JavaScript object
//! literals from a holder's text and finds `container.member` by containment in one. The framework
//! also supplies path and type-parameter helpers, readers of a line of source text that need no
//! context (`source_text`), memoization, compiled regexes cached per thread (`cached_regex`), and
//! reference resurrection.

pub mod cached_regex;
mod cached_regex_segments;
mod cached_regex_segments_lookup;
pub mod cargo_manifest;
pub mod context;
pub(crate) mod disk_paths;
pub mod driver;
pub mod import_path;
pub mod import_resolver;
pub mod import_text;
pub mod jsonc;
pub mod lru_memo;
pub mod memo;
pub mod module_config;
pub mod object_literal;
pub mod path_aliases;
pub mod paths;
pub mod project_config;
pub mod python;
pub mod resurrect_ref;
pub mod source_text;
pub mod store_context;
pub mod type_parameters;
pub mod types;
pub mod workspace_packages;
/// Export readers that work on a file's text alone, with no resolution context.
pub use import_resolver::default_export_binding;
/// Export readers that work on a file's text alone, with no resolution context.
pub use import_resolver::local_export_aliases;
#[cfg(test)]
mod cached_regex_tests;
#[cfg(test)]
mod cached_regex_segments_lookup_tests;
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
