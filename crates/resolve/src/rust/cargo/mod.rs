//! The project's crates, read from its Cargo manifests through the readers of `::resolve_base::cargo_manifest` (the
//! crate graph of the fork's `name-matcher.ts`): the workspace's members by crate name, which project crates each
//! depends on, and whether a `use` from a crate can name an item of another. Scope and framework share one crate map,
//! memoized here (fork getCargoWorkspaceCrateMap, cargo-workspace.ts at 4fdda779); `workspace_crate_map` serves the
//! same map to callers outside the crate.

mod add_crate;
mod cargo_workspace_crate_map;
mod crate_dependency_dir;
mod graph_build;
mod rust_crate;
mod rust_crate_dir_of;
mod rust_crate_graph;
mod rust_crate_graph_of;
mod rust_dependency_crates;
mod rust_files_reached_by_manifests;
mod workspace_dependencies;
#[cfg(test)]
mod workspace_dependencies_tests;
mod rust_project_crates;
mod rust_use_can_reach;
mod workspace_crate_map;
mod workspace_member_dirs;

pub(crate) use cargo_workspace_crate_map::cargo_workspace_crate_map;
pub(crate) use rust_crate_dir_of::rust_crate_dir_of;
pub(crate) use rust_crate_graph::RustCrateGraph;
pub(crate) use rust_crate_graph_of::rust_crate_graph_of;
pub(crate) use rust_dependency_crates::rust_dependency_crates;
pub(crate) use rust_project_crates::rust_project_crates;
pub(crate) use rust_use_can_reach::rust_use_can_reach;
pub use rust_files_reached_by_manifests::rust_files_reached_by_manifests;
pub use workspace_crate_map::workspace_crate_map;

#[cfg(test)]
mod add_crate_tests;
#[cfg(test)]
mod cargo_workspace_crate_map_tests;
#[cfg(test)]
mod crate_dependency_dir_tests;
#[cfg(test)]
mod rust_crate_dir_of_tests;
#[cfg(test)]
mod rust_crate_graph_of_tests;
#[cfg(test)]
mod rust_files_reached_by_manifests_tests;
#[cfg(test)]
mod rust_dependency_crates_tests;
#[cfg(test)]
mod rust_project_crates_tests;
#[cfg(test)]
mod rust_use_can_reach_tests;
#[cfg(test)]
mod workspace_crate_map_tests;
#[cfg(test)]
mod workspace_member_dirs_tests;
