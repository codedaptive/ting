//! `build_base`: write a new base tier file through the Kit's bulk path.

use std::collections::HashMap;
use std::fmt::Display;
use std::path::Path;
use std::sync::Arc;

use corpus_kit::engine::inverted_index_store::IngestPostingsShard;
use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::Storage;

use super::wal::{check_wal, fold_wal};
use ::store::location::remove_database_files;
use search_sidecar::sidecar_not_utf8_text;
use search_sidecar::sidecar_storage;

/// Documents per shard. The Kit's own sharded import (`ingest_batch_import_sharded`) works in slices of this size
/// (`IMPORT_SHARD_ITEMS`), and `merge_shard` has no progress hook, so each merge is a silent stretch: bounding the
/// shard bounds the silence.
pub(super) const BASE_SHARD_DOCS: usize = 2_500;

/// A rebuild calls its progress callback as each this-many-th document is reached while tokenizing, and after each
/// this-many-th document is added to a shard (counted per shard) or inserted as a row. A pulse per 1,000 keeps the gap
/// short for a caller that passes the CLI watchdog's progress pulse (the watchdog stops init after 60 s with no
/// progress and no change to the database or its WAL; a 5,000-reference batch with one report each is what killed
/// init, unresolved).
pub(super) const PROGRESS_PULSE_EVERY: usize = 1_000;

type Failed<'a> = &'a dyn Fn(&str, &dyn Display) -> String;

/// Write the base tier at `path`: the postings of every `(node id, file path, tokens)` in `docs` (the path is not
/// posted). The building store's connection and its Kit store open once; then each run of `BASE_SHARD_DOCS` docs
/// goes through the Kit's bulk path: an `IngestPostingsShard` written in one sorted transaction (9 s for 200k nodes
/// where `index` per node takes 115 s, docs/MOOT-KIT-ISSUES.md item 6), imported by `merge_shard`, then removed. The
/// shard is keyed as the building store is (its `configuration()`), the key `merge_shard` attaches it under. Empty
/// `docs` still write and merge one empty shard. `progress` is called every `PROGRESS_PULSE_EVERY` docs added to a
/// shard, after each shard is written, and after it is merged and removed.
///
/// The store is built under a `.tmp` name in WAL mode. After closing the index connection, the Kit attempts to
/// fold its WAL without VACUUM. After all connections close, a file stat rejects a nonempty WAL or a stat error
/// other than a missing file before renaming to `path`. `path` names a new generation; leftovers are cleared first.
/// The base is never edited because readers reload a changed base whole (item 5 there); changes go to the delta tier.
/// A failed build attempts to remove its shard and temporary store.
pub(super) fn build_base(
    path: &Path,
    docs: &[(&str, &str, Vec<String>)],
    progress: &mut dyn FnMut(),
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
        for shard_docs in shards {
            merge_one_shard(
                &store,
                storage.as_ref(),
                text,
                shard_docs,
                progress,
                &failed,
            )?;
        }
        drop(store);
        fold_wal(storage.as_ref());
        drop(storage);
        check_wal(&building)?;
        std::fs::rename(&building, path).map_err(|err| failed("renaming into", &err))?;
        // The temporary database has moved; only its WAL sidecars can remain.
        remove_database_files(&building).map_err(|err| failed("clearing build files for", &err))
    })();
    if result.is_err() {
        let _ = remove_database_files(&shard_path);
        let _ = remove_database_files(&building);
    }
    result
}

/// Post `docs` to a new shard at `shard_path` keyed as `storage` is, merge it into `store`, and remove it.
fn merge_one_shard(
    store: &InvertedIndexStore,
    storage: &dyn Storage,
    shard_path: &str,
    docs: &[(&str, &str, Vec<String>)],
    progress: &mut dyn FnMut(),
    failed: Failed,
) -> Result<(), String> {
    let mut shard = IngestPostingsShard::create(shard_path, storage.configuration())
        .map_err(|err| failed("creating shard for", &err))?;
    for (index, (id, _, tokens)) in docs.iter().enumerate() {
        let mut freqs: HashMap<String, usize> = HashMap::new();
        for token in tokens {
            *freqs.entry(token.clone()).or_insert(0) += 1;
        }
        shard.add(id, &freqs, tokens.len());
        if (index + 1) % PROGRESS_PULSE_EVERY == 0 {
            progress();
        }
    }
    shard
        .finish()
        .map_err(|err| failed("writing shard for", &err))?;
    progress();
    store
        .merge_shard(shard_path)
        .map_err(|err| failed("merging shard for", &err))?;
    IngestPostingsShard::remove_file(shard_path);
    progress();
    Ok(())
}
