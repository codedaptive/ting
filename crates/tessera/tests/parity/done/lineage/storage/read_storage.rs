use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use store::location::{graph_file_path, own_generation_file_path, search_index_file_path};

use super::{StorageFile, StorageKind, StorageStep};

type SearchFiles = fn(&Path) -> Result<Vec<PathBuf>, String>;
type Pins = BTreeMap<String, BTreeSet<String>>;

pub fn read_storage(dir: &Path, search_files: SearchFiles) -> Result<Vec<StorageStep>, String> {
    let error = |e: std::io::Error| format!("{}: {e}", dir.display());
    let entries = match fs::read_dir(dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        result => result.map_err(error)?,
    };
    let mut dirs = Vec::new();
    for entry in entries {
        let entry = entry.map_err(error)?;
        if entry.file_type().map_err(error)?.is_dir() {
            dirs.push(entry.path());
        }
    }
    dirs.sort();
    dirs.iter().map(|path| read_step(path, search_files)).collect()
}

fn read_step(dir: &Path, search_files: SearchFiles) -> Result<StorageStep, String> {
    let mut files = read_files(&dir.join("files.tsv"))?;
    let mirror = dir.join("mirror");
    let path = |file: &StorageFile| mirror.join(&file.area).join(&file.name);
    let present: HashSet<_> = files.iter().map(path).collect();
    let mut pins = Pins::new();
    let mut unread = Vec::new();
    let mut kinds = HashMap::new();
    let mut searches = HashSet::new();
    for (area, store, kind) in stores(dir, &mirror, &mut pins, &mut unread)? {
        if kinds.insert(store.clone(), kind).is_some() {
            continue;
        }
        if present.contains(&store) {
            searches.extend(search_files(&search_index_file_path(&store))?);
        } else {
            let name = store.strip_prefix(mirror.join(&area)).map_err(|e| format!("{}: {e}", store.display()))?;
            files.push(StorageFile { area, name: name.to_string_lossy().into_owned(), bytes: None, kind });
        }
    }
    for file in &mut files {
        let key = path(file);
        if let Some(kind) = kinds.get(&key) {
            file.kind = *kind;
        } else if searches.contains(&key) {
            file.kind = StorageKind::Search;
        }
    }
    Ok(StorageStep {
        step: dir.file_name().unwrap_or_default().to_string_lossy().into_owned(),
        files,
        pins: pins.into_iter().map(|(id, folders)| (id, folders.into_iter().collect())).collect(),
        unread,
        peak: fs::read_to_string(dir.join("peak.txt")).ok().and_then(|s| s.trim().parse().ok()),
    })
}

fn stores(
    dir: &Path,
    mirror: &Path,
    pins: &mut Pins,
    unread: &mut Vec<String>,
) -> Result<Vec<(String, PathBuf, StorageKind)>, String> {
    let mut stores = Vec::new();
    for (level, folder) in read(&dir.join("folders.tsv"))?.lines().filter_map(|line| line.split_once('\t')) {
        let status = fs::read(dir.join("status").join(format!("{level}.json")))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        let Some(entries) = status.as_ref().and_then(|json| json["indexState"].as_array()) else {
            unread.push(folder.into());
            continue;
        };
        let Some((own, parents)) = entries.split_first() else {
            continue;
        };
        if let Some(generation) = own["generation"].as_u64() {
            let area = format!("{folder}/.ccting");
            let path = own_generation_file_path(&mirror.join(&area), generation);
            stores.push((area, path, StorageKind::Generation));
        }
        for id in parents.iter().filter_map(|entry| entry["graph"].as_str()) {
            pins.entry(id.into()).or_default().insert(folder.into());
            stores.push(("state".into(), graph_file_path(&mirror.join("state"), id), StorageKind::Graph));
        }
    }
    unread.sort();
    Ok(stores)
}

fn read_files(path: &Path) -> Result<Vec<StorageFile>, String> {
    let mut files = Vec::new();
    for (i, line) in read(path)?.lines().enumerate() {
        let malformed = || format!("{}:{}: malformed file row", path.display(), i + 1);
        let mut fields = line.split('\t');
        let area = fields.next().filter(|s| !s.is_empty()).ok_or_else(malformed)?;
        let name = fields.next().filter(|s| !s.is_empty()).ok_or_else(malformed)?;
        let bytes = fields.next().and_then(|s| s.parse().ok()).ok_or_else(malformed)?;
        if fields.next().is_some() {
            return Err(malformed());
        }
        files.push(StorageFile { area: area.into(), name: name.into(), bytes: Some(bytes), kind: StorageKind::Other });
    }
    Ok(files)
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}
