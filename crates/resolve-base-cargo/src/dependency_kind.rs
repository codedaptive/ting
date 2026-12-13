//! `DependencyKind`: the table a manifest names a dependency in.

/// `[dependencies]` (per-target ones included), `[dev-dependencies]`, `[build-dependencies]`, or
/// `[workspace.dependencies]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DependencyKind {
    Normal,
    Dev,
    Build,
    Workspace,
}
