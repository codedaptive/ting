//! JS/TS workspace (monorepo) package resolution (fork `workspace-packages.ts`): the members of npm, yarn, bun and
//! pnpm workspaces, ohpm `file:` dependencies and npm path dependencies, and the rewrite of an import of one of them.

mod collect_path_deps;
mod compile_glob;
mod expand_workspace_glob;
mod exported_targets;
mod glob_step;
mod load_workspace_packages;
mod match_package;
mod package_entries;
mod path_deps;
mod read_ohpm_file_deps;
mod read_package_entries;
mod read_workspace_globs;
mod resolve_workspace_import;
mod workspace_fingerprint;
mod workspace_targets_of;
pub use load_workspace_packages::load_workspace_packages;
pub use package_entries::PackageEntries;
pub use resolve_workspace_import::resolve_workspace_import;
pub use workspace_fingerprint::workspace_fingerprint;
pub use package_entries::WorkspaceImportTargets;
pub use package_entries::WorkspacePackages;
pub use workspace_targets_of::workspace_targets_of;
