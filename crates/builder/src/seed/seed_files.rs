use std::path::PathBuf;

pub(super) struct SeedFiles {
    pub(super) target: PathBuf,
    pub(super) dir: PathBuf,
    pub(super) db: PathBuf,
    pub(super) staged: PathBuf,
    pub(super) staged_search: Vec<(PathBuf, String)>,
    pub(super) counts_filled: Option<(u64, u64)>,
    pub(super) installed_search: Vec<PathBuf>,
    pub(super) gitignore: Option<super::OwnFile>,
    pub(super) wal: Option<super::OwnFile>,
    pub(super) cleaned: bool,
}
