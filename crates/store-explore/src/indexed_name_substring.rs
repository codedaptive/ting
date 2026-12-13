//! `indexed_name_substring`: reader-only revision cache, including unsupported-name states.

use crate::build_name_substring_index;
use crate::name_substring_scan_order;
use crate::search_name_substring;
use crate::NAME_SUBSTRING_KINDS;
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::sync::MutexGuard;
use std::sync::PoisonError;
use store_connection::Database;
use store_connection::NameSubstringIndex;
use store_kit::StoreError;
use store_types::NameSubstringMatch;
use store_types::NameSubstringOptions;

/// The memo entry: None when empty, else a revision and its index, which is None when that revision's names cannot
/// be indexed.
type Memo = Option<(u64, Option<Arc<NameSubstringIndex>>)>;

/// None asks the unchanged SQL path. Writers never build or retain an index, including in transactions.
pub(crate) fn indexed_name_substring(
    store: &Database,
    substring: &str,
    options: &NameSubstringOptions,
) -> Result<Option<Vec<NameSubstringMatch>>, StoreError> {
    let kinds: Vec<_> = options.kinds.iter().map(ToString::to_string).collect();
    if store.writable || kinds.is_empty() || !options.languages.is_empty()
        // SQLite LIKE decodes U+FFFE/U+FFFF as U+FFFD; literal Rust matching would disagree.
        || substring.is_empty() || substring.contains(['%', '\0', '\u{fffe}', '\u{ffff}'])
        // SQLite's default LIKE ceiling is 50,000 bytes; the scan adds two '%' bytes. The 30,000-kind
        // guard leaves parameter headroom, as the store's chunked reads do. Size errors stay with SQL.
        || substring.len() > 49_998 || kinds.len() > 30_000
        || kinds.iter().any(|k| !NAME_SUBSTRING_KINDS.contains(&k.as_str()))
    {
        return Ok(None);
    }
    memoised_search(store, substring, &kinds, options)
}

/// The search on this revision's shared index. The memo lock is held only to read or insert the entry: the build,
/// the scan-order calibration, the scan and the rehydration run without it, so one reader's build never holds up
/// another reader's memo lookup. Two readers that miss at one revision may both build; either result is kept.
fn memoised_search(
    store: &Database,
    substring: &str,
    kinds: &[String],
    options: &NameSubstringOptions,
) -> Result<Option<Vec<NameSubstringMatch>>, StoreError> {
    loop {
        let generation = store.memo_generation.load(Ordering::SeqCst);
        let revision = store.revision()?;
        let cached = match &*memo(store) {
            Some((stamp, index)) if *stamp == revision => Some(index.clone()),
            _ => None,
        };
        let index = match cached {
            Some(index) => index,
            None => {
                let built = build_name_substring_index(store);
                // An index built across a commit may mix two revisions: build again.
                if store.revision()? != revision {
                    continue;
                }
                let built = built?.map(Arc::new);
                let mut memo = memo(store);
                // A reconnect since this read began has dropped the memo; this build must not refill it.
                if store.memo_generation.load(Ordering::SeqCst) == generation {
                    *memo = Some((revision, built.clone()));
                }
                built
            }
        };
        let answer = match &index {
            Some(index) => search_index(store, index, substring, kinds, options),
            None => Ok(None),
        };
        // Build, scan-order calibration and hit rehydration are separate reads. Neither mixed-commit nodes nor
        // errors from an intervening state may escape: retry the complete read after a commit. A scan order
        // calibrated after the commit may stay in this revision's entry, which no later read's revision matches.
        if store.revision()? == revision {
            return answer;
        }
    }
}

/// The indexed hits in the native scan order, rehydrated; None when this kind shape keeps SQL.
fn search_index(
    store: &Database,
    index: &NameSubstringIndex,
    substring: &str,
    kinds: &[String],
    options: &NameSubstringOptions,
) -> Result<Option<Vec<NameSubstringMatch>>, StoreError> {
    let Some(order) = name_substring_scan_order(store, index, kinds)? else {
        return Ok(None);
    };
    let Some(ids) = search_name_substring(index, substring, kinds, options, order) else {
        return Ok(None);
    };
    let refs: Vec<_> = ids.iter().map(String::as_str).collect();
    let mut nodes: HashMap<_, _> =
        store_reads::nodes_by_ids(store, &refs)?.into_iter().map(|n| (n.id.clone(), n)).collect();
    Ok(Some(
        ids.into_iter()
            .filter_map(|id| nodes.remove(&id))
            .map(|node| NameSubstringMatch { node, score: 1.0 })
            .collect(),
    ))
}

/// The name-substring memo, locked for as long as the guard lives. Its entry is replaced whole, so a poisoned lock
/// is taken as it is.
fn memo(store: &Database) -> MutexGuard<'_, Memo> {
    store.name_substring_memo.lock().unwrap_or_else(PoisonError::into_inner)
}
