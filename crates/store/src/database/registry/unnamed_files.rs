use std::collections::{BTreeMap, HashSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::named_files::named_files;
use super::{RecoveryFinding, RegistryState};
use crate::database::base::file_error::file_error;
use crate::location::{search_index_file_path, search_tier_suffix, IdentityName};
use crate::StoreError;

enum Folder {
    Graphs,
    Preparing,
    Own,
}

pub(super) fn unnamed_files(
    dir: &Path, state: &RegistryState, only: Option<&Path>,
) -> Result<BTreeMap<PathBuf, RecoveryFinding>, StoreError> {
    let named = named_files(dir, state);
    let graphs = dir.join("graphs");
    let mut folders = vec![(graphs.join("preparing"), Folder::Preparing), (graphs, Folder::Graphs)];
    for layer in &state.own_layers {
        folders.push((Path::new(&layer.key.folder).join(&layer.key.index_folder), Folder::Own));
    }
    let mut files = BTreeMap::new();
    for (folder, kind) in folders {
        if only.is_some_and(|path| path.parent() != Some(&folder)) {
            continue;
        }
        let entries = match folder.read_dir() {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(file_error(&folder, error)),
        };
        for entry in entries {
            let entry = entry.map_err(|error| file_error(&folder, error))?;
            let path = entry.path();
            if only.is_some_and(|target| target != path) || named.contains(&path) {
                continue;
            }
            if !entry.file_type().map_err(|error| file_error(&path, error))?.is_file() {
                continue;
            }
            if let Some(finding) = classify(&path, &kind, &named, state.rebuilt_at) {
                files.insert(path, finding);
            }
        }
    }
    Ok(files)
}

fn classify(
    path: &Path, folder: &Folder, named: &HashSet<PathBuf>, rebuilt_at: Option<i64>,
) -> Option<RecoveryFinding> {
    let stem = path.file_name()?.to_str()?.strip_suffix(".db")?;
    let store = stem
        .rsplit_once(".search")
        .map(|(name, _)| path.with_file_name(format!("{name}.db")))
        .filter(|store| search_tier_suffix(&search_index_file_path(store), path).is_some());
    if store.as_ref().is_some_and(|file| {
        file.is_file() || named.contains(&search_index_file_path(file))
    }) {
        return None;
    }
    let identity = match folder {
        Folder::Graphs => matches!(IdentityName::of(path), Some(IdentityName::Graph(_))),
        Folder::Preparing => false,
        Folder::Own => {
            let IdentityName::Own(_) = IdentityName::of(store.as_deref().unwrap_or(path))? else {
                return None;
            };
            store.is_none()
        }
    };
    let path = path.to_owned();
    Some(match rebuilt_at {
        Some(rebuilt_at) if identity => RecoveryFinding::Unadopted { path, rebuilt_at },
        _ => RecoveryFinding::UnnamedFile { path },
    })
}
