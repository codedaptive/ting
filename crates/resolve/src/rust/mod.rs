//! Rust resolution: lexical names, type paths and typed or source-written receivers.
//!
//! - `scopes` a file's blocks, functions and local bindings, read from its text (fork `rust-scopes.ts`).
//! - `cargo` the project's crates and their dependencies, read from the Cargo manifests by
//!   `::resolve_base::cargo_manifest` (fork `name-matcher.ts`'s crate graph); `workspace_crate_map` is its public
//!   entry, and `crate::workspace_unit` reads its crate graph.
//! - `uses` what a file's `use`s bind, and its inline modules.
//! - `modules` the module tree, walked as Rust does: a path's module, a module's items, the `use`s in scope; the
//!   walk `crate::module_path` reads.
//! - `scope` what a bare name or a path means where it is written: the scope filter and gate, the names the scope
//!   binds (a local, a rename), a path's item, a name from the standard library.
//! - `paths` associated-function paths and impl self-type identity.
//! - `types` written-type readers, lexical type lookup and std method tables.
//! - `values` types read from bindings, fields, patterns and call signatures.
//! - `receivers` self, typed, lending and written-chain receiver evidence and matching.
//! - `calls` Rust-exclusive method decisions, ahead of shared receiver and fuzzy strategies.
//! - `call_shape` original-source syntax guards for shared exact and fuzzy candidates.
//!
//! What the rules read is kept in a `RustMemo` on the resolver (`ReferenceResolver::clear_caches` drops it).

pub(crate) mod call_shape;
pub(crate) mod calls;
pub(crate) mod cargo;
pub(crate) mod modules;
pub(crate) mod paths;
pub(crate) mod receivers;
pub(crate) mod scope;
pub(crate) mod scopes;
pub(crate) mod types;
pub(crate) mod uses;
pub(crate) mod values;
mod rust_cx;
mod rust_lines_of;
mod rust_memo;
mod rust_memo_clear;
mod rust_nodes_changed;
#[cfg(test)]
mod rust_nodes_changed_tests;
mod rust_outside_bodies_changed;
pub(crate) use rust_nodes_changed::rust_nodes_changed;
pub(crate) use rust_outside_bodies_changed::rust_outside_bodies_changed;
pub(crate) use rust_cx::RustCx;
pub(crate) use rust_lines_of::rust_lines_of;
pub use cargo::rust_files_reached_by_manifests;
pub use cargo::workspace_crate_map;
pub use rust_memo::RustMemo;
#[cfg(test)]
mod rust_lines_of_tests;
#[cfg(test)]
mod rust_memo_clear_tests;
#[cfg(test)]
mod rust_outside_bodies_changed_tests;
