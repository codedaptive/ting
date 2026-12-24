use std::ffi::OsStr;
use std::path::Path;

use super::{
    lock_temp_suffix, search_tier_suffix, seed_staged_search_path, seed_staging_name, TingEntry,
    COLD_SHARD_SUFFIX, DATABASE_FILENAME, GITIGNORE_FILENAME, INSTALL_KEY_FILE,
    LOCK_TAKEOVER_SUFFIX, REBUILD_LOCK_FILE, SEARCH_BUILDING_SUFFIX, SEARCH_INDEX_FILENAME,
    SEARCH_SHARD_SUFFIX, SEARCH_TABLES_SHARD_SUFFIX, SQLITE_SIDE_SUFFIXES, WRITER_LOCK_FILE,
};

const BUILD_SUFFIXES: [&str; 4] = [
    SEARCH_BUILDING_SUFFIX,
    SEARCH_SHARD_SUFFIX,
    SEARCH_TABLES_SHARD_SUFFIX,
    COLD_SHARD_SUFFIX,
];

pub fn ting_entry_of(name: &OsStr) -> Option<TingEntry> {
    let name = name.to_str()?;
    match name {
        WRITER_LOCK_FILE | REBUILD_LOCK_FILE => return Some(TingEntry::Lock),
        DATABASE_FILENAME => return Some(TingEntry::Store),
        INSTALL_KEY_FILE => return Some(TingEntry::Key),
        GITIGNORE_FILENAME => return Some(TingEntry::Gitignore),
        _ if is_lock_helper(name) => return Some(TingEntry::File),
        _ => {}
    }
    match without_side_suffix(name) {
        DATABASE_FILENAME => Some(TingEntry::StoreSide),
        base => is_ting_db_or_build_file(base).then_some(TingEntry::File),
    }
}

fn is_lock_helper(name: &str) -> bool {
    [WRITER_LOCK_FILE, REBUILD_LOCK_FILE]
        .iter()
        .filter_map(|lock| name.strip_prefix(lock))
        .any(|rest| {
            let after_takeover = rest.strip_prefix(LOCK_TAKEOVER_SUFFIX);
            after_takeover == Some("")
                || is_lock_temp_suffix(after_takeover.unwrap_or(rest)).unwrap_or(false)
        })
}

fn is_lock_temp_suffix(rest: &str) -> Option<bool> {
    let (pid, counters) = rest.strip_prefix('.')?.strip_suffix(".tmp")?.split_once('.')?;
    let (nanos, n) = counters.split_once('.')?;
    Some(rest == lock_temp_suffix(pid.parse().ok()?, nanos.parse().ok()?, n.parse().ok()?))
}

fn without_side_suffix(name: &str) -> &str {
    SQLITE_SIDE_SUFFIXES
        .iter()
        .find_map(|suffix| name.strip_suffix(suffix))
        .unwrap_or(name)
}

fn is_ting_db_or_build_file(name: &str) -> bool {
    is_ting_db(name)
        || BUILD_SUFFIXES
            .iter()
            .filter_map(|suffix| name.strip_suffix(suffix))
            .any(is_ting_db)
}

fn is_ting_db(name: &str) -> bool {
    name == DATABASE_FILENAME
        || search_tier_suffix(Path::new(SEARCH_INDEX_FILENAME), Path::new(name)).is_some()
        || is_seed_file(name)
}

fn is_seed_file(name: &str) -> bool {
    let Some(staged) = seed_staged_file(name) else {
        return false;
    };
    name == staged
        || search_tier_suffix(&seed_staged_search_path(Path::new(&staged), ""), Path::new(name))
            .is_some()
}

fn seed_staged_file(name: &str) -> Option<String> {
    let seed = name.strip_prefix(DATABASE_FILENAME)?.strip_prefix(".seed-")?;
    let (pid, rest) = seed.split_once('-')?;
    let (tag, _) = rest.split_once(".tmp")?;
    let is_hex = !tag.is_empty() && tag.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    is_hex.then_some(seed_staging_name(pid.parse().ok()?, tag))
}
