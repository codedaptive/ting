use crate::error::SeedError;
use crate::ownership::OwnFile;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use store::location::GITIGNORE_CONTENT;

/// The paths of one seed and the files it wrote, which a failed seed removes and nothing else (seed.ts:686-702).
pub(crate) struct SeedFiles {
    /// The target worktree's root.
    pub(crate) target: PathBuf,
    /// The target's data directory.
    pub(crate) dir: PathBuf,
    /// The target's database path.
    pub(crate) db: PathBuf,
    /// The staged copy (`staging_name`) in `dir`.
    pub(crate) staged: PathBuf,
    /// The search sidecar's staged copies (`stage_search_sidecar`), each with the file name it is installed under.
    pub(crate) staged_search: Vec<(PathBuf, String)>,
    /// The sidecar files this seed installed in `dir`.
    pub(crate) installed_search: Vec<PathBuf>,
    /// The `.gitignore` this seed wrote, as written.
    pub(crate) gitignore: Option<super::OwnFile>,
    /// The empty `<db>-wal` this seed wrote, as written.
    pub(crate) wal: Option<super::OwnFile>,
    /// Whether the failure cleanup has already run (under the install's lock).
    pub(crate) cleaned: bool,
}

/// `Clone`: an APFS clone (`cp -c`), sharing the source's blocks. `Copy`: a full byte copy. The fork's third
/// method, `backup` (SQLite's online backup, seed.ts:537-555), is not here: the store has no backup call, so a
/// seed that cannot fence its source fails with `SourceBusy` instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedMethod {
    Clone,
    Copy,
}

/// How the index was copied, and the seed nonce stamped into it (the fork's `SeedResult`); the caller records the
/// nonce in the project registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedResult {
    pub method: SeedMethod,
    pub nonce: String,
}

/// The file every data directory carries.
const GITIGNORE: &str = ".gitignore";

/// Write `<target_dir>/.gitignore` with store's `GITIGNORE_CONTENT`, the standard text `init` writes (server spec
/// rule 0: a header line and a bare `*`, no `!.gitignore` line). The fork's `writeTargetGitignore` (seed.ts:601-614)
/// copies the source's file; Ting does not, so a seed never carries the source's text into the target. Created
/// exclusively, so one already there (another initializer's, a user's) stays as it is and None is returned; otherwise
/// the file as written.
pub(crate) fn write_target_gitignore(target_dir: &Path) -> Result<Option<OwnFile>, SeedError> {
    let path = target_dir.join(GITIGNORE);
    let mut file = match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    file.write_all(GITIGNORE_CONTENT.as_bytes())?;
    Ok(OwnFile::read(&path))
}
