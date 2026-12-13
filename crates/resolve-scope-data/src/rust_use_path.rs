//! `RustUsePath`: one path a `use` binds.

use crate::rust_use_scope::RustUseScope;

/// A path a `use` binds (the fork's `RustUsePath`).
#[derive(Debug, Clone, PartialEq)]
pub struct RustUsePath {
    /// The path as written, less any `as` alias: `["crate", "sync", "watch", "Receiver"]`.
    pub segs: Vec<String>,
    /// The offset of its `use` statement's match in the file (the character before `use`, or 0), which decides the
    /// module the path starts from.
    pub at: usize,
    /// A `pub use` (of any reach), which a glob over its module passes on.
    pub is_pub: bool,
    /// The braces of the block it is written in, where alone it binds its name; `None` for a `use` of the module
    /// itself (at a file's top level, in an inline `mod … { }`, or in a macro's braces there: `cfg_rt! { use …; }`).
    pub scope: Option<RustUseScope>,
}
