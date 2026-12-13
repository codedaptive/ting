//! `RustModule`: a Rust module, by where its items are written.

/// A Rust module (the fork's `RustModule`).
#[derive(Debug, Clone, PartialEq)]
pub struct RustModule {
    /// The file its items are written in.
    pub file: String,
    /// Where the files of the modules it declares live: `src/sync` for `src/sync/mod.rs` and `src/sync.rs` alike.
    pub dir: String,
    /// Its block's index among the file's inline modules (`RustUses::blocks`), for a module declared inline (`mod
    /// futures { … }`); `None` for the file's own.
    pub block: Option<usize>,
    /// A crate's root (`lib.rs`, `main.rs`, a test target's file), which nothing is above.
    pub root: bool,
    /// The package's other root, which holds crate-root items too: the `main.rs` beside its `lib.rs`.
    pub alt: Option<String>,
}
