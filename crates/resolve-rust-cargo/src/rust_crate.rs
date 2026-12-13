//! `RustCrate`: one of the project's crates, as its manifest describes it.

use std::collections::{BTreeMap, BTreeSet};

/// A project crate (the fork's `RustCrate`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RustCrate {
    /// Its crate name, the only name code reaches it by: the `[lib]` name when its manifest sets one, else the
    /// package name with `-` as `_` (`tokio_test`).
    pub name: String,
    /// Its package name with `-` as `_`: how a dependency without a path, and a manifest's dependency key that does
    /// not rename it, find it.
    pub package: String,
    /// Each dependency of any kind that is a project crate: the name code writes → that crate's directory.
    pub keys: BTreeMap<String, String>,
    /// The project crates its `[dependencies]` name, by directory: the ones it can re-export from.
    pub deps: BTreeSet<String>,
    /// The library root its manifest gives a `path` of its own (`[lib] path = …`), as a project file.
    pub lib: Option<String>,
    /// The binaries' roots its manifest gives a `path` (ripgrep's `crates/core/main.rs`), as project files.
    pub bins: Vec<String>,
    /// The example, test and bench roots the manifest places with a `path`, as project files (fork 4fdda779).
    pub others: Vec<String>,
}
