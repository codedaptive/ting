//! `GoModWalkEnd`: where `walk_to_go_module` stopped.

/// Why the walk up from a folder toward the root stopped. Each folder is project-relative, `""` for the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GoModWalkEnd<'a> {
    /// The `go.mod` in `dir` has a `module` directive declaring `module_path`.
    Found { dir: &'a str, module_path: String },
    /// The root was walked and no `go.mod` on the way had a `module` directive.
    Root,
    /// The caller already knows this folder's answer; it was not read.
    Known(&'a str),
}
