//! The data directory names a project's index lives under (the fork's `src/directory.ts`).

/// The default data directory WSL gives a fresh project on a Windows drive to keep its index separate from
/// Windows' default `.ccting` directory (issue #995); an explicit `CCTING_DIR` overrides this selection.
pub const WSL_INDEX_DIR: &str = ".ccting-wsl";
