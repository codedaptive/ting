use std::fmt::Display;
use std::path::Path;
use std::sync::Arc;

use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::{
    SqliteShard, Storage,
    TypedValue::{Int, Text},
};

use super::insert_rows_chunked::insert_rows_chunked;
use super::merge_window::merge_window;
use super::postings_rows::postings_rows;
use super::unsynced_shard::unsynced_shard;

use super::sidecar_not_utf8_text::sidecar_not_utf8_text;
use super::sidecar_storage::sidecar_storage;
use ::store::checkpoint_wal_only;
use ::store::location::remove_database_files;

const BASE_SHARD_DOCS: usize = 250_000;
const SHARD_DDL: &str = "CREATE TABLE iix_termfreqs (
    term TEXT NOT NULL, item_id TEXT NOT NULL, freq INTEGER NOT NULL,
    PRIMARY KEY (term, item_id)
);
CREATE TABLE iix_doclens (
    item_id TEXT NOT NULL PRIMARY KEY, length INTEGER NOT NULL
);";

pub(super) const PROGRESS_PULSE_EVERY: usize = 1_000;

type Failed<'a> = &'a dyn Fn(&str, &dyn Display) -> String;

pub(super) fn build_base(
    path: &Path,
    docs: &[(&str, &str, Vec<String>)],
    progress: &mut dyn FnMut(),
) -> Result<(), String> {
    build(path, docs, progress, &|_| {})
}

#[cfg(test)]
pub(super) fn build_base_before_wal_check(
    path: &Path,
    docs: &[(&str, &str, Vec<String>)],
    before_wal_check: &dyn Fn(&Path),
) -> Result<(), String> {
    build(path, docs, &mut || {}, before_wal_check)
}

fn build(
    path: &Path,
    docs: &[(&str, &str, Vec<String>)],
    progress: &mut dyn FnMut(),
    before_wal_check: &dyn Fn(&Path),
) -> Result<(), String> {
    let failed =
        |what: &str, err: &dyn Display| format!("search sidecar: {what} {}: {err}", path.display());
    let mut name = path.as_os_str().to_owned();
    name.push(".tmp");
    let building = std::path::PathBuf::from(name);
    let mut name = path.as_os_str().to_owned();
    name.push(".shard");
    let shard_path = std::path::PathBuf::from(name);
    let result = (|| {
        for stale in [&shard_path, &building, path] {
            remove_database_files(stale).map_err(|err| failed("clearing", &err))?;
        }
        let text = shard_path
            .to_str()
            .ok_or_else(|| sidecar_not_utf8_text(&shard_path))?;
        let storage: Arc<dyn Storage> = Arc::new(sidecar_storage(&building, 30.0)?);
        let store = InvertedIndexStore::open_for_storage(&storage)
            .map_err(|err| failed("opening base for", &err))?;
        let shards: Vec<&[(&str, &str, Vec<String>)]> = if docs.is_empty() {
            vec![docs]
        } else {
            docs.chunks(BASE_SHARD_DOCS).collect()
        };
        merge_window(storage.as_ref(), &["idx_iix_tf_item"], &mut || {
            for shard_docs in &shards {
                merge_one_shard(
                    &store,
                    storage.as_ref(),
                    text,
                    shard_docs,
                    progress,
                    &failed,
                )?;
            }
            Ok(())
        })?;
        drop(store);
        fold_wal(storage.as_ref());
        drop(storage);
        before_wal_check(&building);
        check_wal(&building)?;
        std::fs::rename(&building, path).map_err(|err| failed("renaming into", &err))?;
        remove_database_files(&building).map_err(|err| failed("clearing build files for", &err))
    })();
    if result.is_err() {
        let _ = remove_database_files(&shard_path);
        let _ = remove_database_files(&building);
    }
    result
}

fn merge_one_shard(
    store: &InvertedIndexStore,
    storage: &dyn Storage,
    shard_path: &str,
    docs: &[(&str, &str, Vec<String>)],
    progress: &mut dyn FnMut(),
    failed: Failed,
) -> Result<(), String> {
    let shard = unsynced_shard(shard_path, storage.configuration(), SHARD_DDL)
        .map_err(|err| failed("creating shard for", &err))?;
    let (postings, lengths) = postings_rows(docs, progress);
    insert_rows_chunked(
        &shard,
        "iix_termfreqs",
        &["term", "item_id", "freq"],
        &postings,
        |&(term, id, freq)| vec![Text(term.into()), Text(id.into()), Int(freq)],
        progress,
    )
    .map_err(|err| failed("writing shard for", &err))?;
    insert_rows_chunked(
        &shard,
        "iix_doclens",
        &["item_id", "length"],
        &lengths,
        |&(id, length)| vec![Text(id.into()), Int(length)],
        progress,
    )
    .map_err(|err| failed("writing shard for", &err))?;
    shard
        .close()
        .map_err(|err| failed("closing shard for", &err))?;
    progress();
    store
        .merge_shard(shard_path)
        .map_err(|err| failed("merging shard for", &err))?;
    SqliteShard::remove_file(shard_path);
    progress();
    Ok(())
}

fn fold_wal(storage: &dyn Storage) {
    let _ = checkpoint_wal_only(storage);
}

fn check_wal(building: &Path) -> Result<(), String> {
    let mut name = building.as_os_str().to_owned();
    name.push("-wal");
    let wal = std::path::PathBuf::from(name);
    match std::fs::metadata(&wal) {
        Ok(metadata) if metadata.len() > 0 => Err(format!(
            "search sidecar: {} contains {} bytes after closing the build",
            wal.display(),
            metadata.len()
        )),
        Ok(_) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(format!(
            "search sidecar: cannot stat {}: {err}",
            wal.display()
        )),
    }
}
