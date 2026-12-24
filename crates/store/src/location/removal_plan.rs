use std::fs::{DirEntry, FileType};
use std::io;
use std::path::{Path, PathBuf};

use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;
use super::{ting_entry_of, KeptEntry, KeptReason, TingEntry, DATABASE_FILENAME, GITIGNORE_CONTENT};

pub(super) struct RemovalPlan {
    pub(super) removals: Vec<(PathBuf, FileType)>,
    pub(super) kept: Vec<KeptEntry>,
    pub(super) has_lock: bool,
}

impl RemovalPlan {
    pub(super) fn of(dir: &Path) -> io::Result<Self> {
        let (mut removals, mut sides, mut store, mut key) = (Vec::new(), Vec::new(), None, None);
        let mut kept = Vec::new();
        let mut has_lock = false;
        let mut store_is_kept = false;
        let store_is_foreign = is_foreign_store(&dir.join(DATABASE_FILENAME));
        for entry in std::fs::read_dir(dir)?.collect::<io::Result<Vec<DirEntry>>>()? {
            let path = entry.path();
            let file_type = entry.file_type()?;
            let kind = ting_entry_of(&entry.file_name());
            let verdict = match kind {
                Some(TingEntry::Store | TingEntry::StoreSide) if store_is_foreign => Err(KeptReason::Foreign),
                _ => removable(&path, file_type, kind)?,
            };
            match verdict {
                Ok(TingEntry::Lock) => has_lock = true,
                Ok(TingEntry::File | TingEntry::Gitignore) => removals.push((path, file_type)),
                Ok(TingEntry::StoreSide) => sides.push((path, file_type)),
                Ok(TingEntry::Store) => store = Some((path, file_type)),
                Ok(TingEntry::Key) => key = Some((path, file_type)),
                Err(reason) => {
                    store_is_kept |= matches!(kind, Some(TingEntry::Store | TingEntry::StoreSide));
                    kept.push(KeptEntry { path, reason });
                }
            }
        }
        removals.sort_by(|a, b| a.0.cmp(&b.0));
        sides.sort_by(|a, b| a.0.cmp(&b.0));
        removals.extend(sides);
        removals.extend(store);
        if store_is_kept {
            kept.extend(key.map(|(path, _)| KeptEntry { path, reason: KeptReason::KeyHeld }));
        } else {
            removals.extend(key);
        }
        kept.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(Self { removals, kept, has_lock })
    }
}

fn is_foreign_store(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0)
        && probe_schema(path) == SchemaProbeResult::NotSqlite
}

fn removable(
    path: &Path,
    file_type: FileType,
    kind: Option<TingEntry>,
) -> io::Result<Result<TingEntry, KeptReason>> {
    Ok(match kind {
        None | Some(TingEntry::Gitignore) if file_type.is_symlink() => Err(KeptReason::Link),
        Some(TingEntry::Gitignore)
            if file_type.is_file() && std::fs::read(path)? != GITIGNORE_CONTENT.as_bytes() =>
        {
            Err(KeptReason::EditedGitignore)
        }
        Some(kind) if file_type.is_symlink() || file_type.is_file() => Ok(kind),
        _ => Err(KeptReason::Foreign),
    })
}
