//! `RustUses`: what a Rust file's `use`s bind, and its inline modules.

use std::collections::{BTreeMap, BTreeSet};

use crate::rust_mod_block::RustModBlock;
use crate::rust_use_path::RustUsePath;

/// A Rust file's `use`s and layout, as `rust_uses_of` reads them (the fork's `RustUses`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RustUses {
    /// Every identifier in the file's project `use` trees (not `std::` / `core::` / `alloc::` ones, nor a dependency's).
    pub names: BTreeSet<String>,
    /// `X` of each project `use …::X::*` (`super` for `use super::*`).
    pub globs: BTreeSet<String>,
    /// Names the file imports from outside the project: `use std::task::{Context, Poll}`, `use futures::Stream`.
    pub external: BTreeSet<String>,
    /// The items the file's project `use`s bind: their leaves, not the paths they walk.
    pub bound: BTreeSet<String>,
    /// Each bound item → the first segment of every path that binds it (`crate`, `super`, `tokio_test`).
    pub bound_from: BTreeMap<String, BTreeSet<String>>,
    /// Each name a project `use` binds → the paths that bind it (`Receiver` → `crate::sync::watch::Receiver`).
    pub paths: BTreeMap<String, Vec<RustUsePath>>,
    /// Each name a `use` from the standard library binds → those paths (`fs` → `std::fs`).
    pub std_paths: BTreeMap<String, Vec<RustUsePath>>,
    /// The modules its project `use … ::*` globs bring in, as paths.
    pub glob_paths: Vec<RustUsePath>,
    /// The modules the file declares inline (`mod tests { … }`), in source order.
    pub blocks: Vec<RustModBlock>,
    /// Modules it declares with a `#[path = "…"]` of their own (often one per cfg), whose file its name cannot tell.
    pub path_mods: BTreeSet<String>,
    /// Modules it declares out of line with no `#[path]` (`mod name;`): the files the regular rules name (fork `mods`).
    pub plain_mods: BTreeSet<String>,
    /// Whether it starts a binary of its own: a top-level `fn main` or `#![no_main]` (a trybuild case, a fuzz target).
    pub main: bool,
    /// Whether every brace closes, so `blocks` can be trusted to say what is inside them.
    pub balanced: bool,
    /// The byte offset each line starts at.
    pub line_starts: Vec<usize>,
}
