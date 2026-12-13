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

pub use resolve_base_cache::cached_regex;
pub use resolve_base_cargo as cargo_manifest;
pub use resolve_base_model::context;
pub use resolve_base_model::driver;
pub use resolve_base_paths_import as import_path;
pub use resolve_base_resolver as import_resolver;
pub use resolve_base_imports as import_text;
pub use resolve_base_jsonc as jsonc;
pub use resolve_base_cache::lru_memo;
pub use resolve_base_cache::memo;
pub use resolve_base_snapshot as module_config;
pub use resolve_base_objects as object_literal;
pub use resolve_base_aliases as path_aliases;
pub use resolve_base_paths as paths;
pub use resolve_base_config as project_config;
pub use resolve_base_python as python;
pub use resolve_base_resurrect as resurrect_ref;
pub use resolve_base_text as source_text;
pub use resolve_base_store as store_context;
#[cfg(feature = "test-support")]
pub use resolve_base_model::test_support;
pub use resolve_base_generics as type_parameters;
pub use resolve_base_model::types;
pub use resolve_base_packages as workspace_packages;
pub use import_resolver::{default_export_binding, local_export_aliases};
