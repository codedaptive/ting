//! `GoModule`: a Go module of the project.

/// A `go.mod` of the project (fork `src/resolution/go-module.ts:21-26`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoModule {
    /// The path its `module` directive declares, e.g. `github.com/go-chi/chi/v5`.
    pub module_path: String,
    /// The project-relative directory holding the `go.mod`, `""` for the project root.
    pub root_dir: String,
}
