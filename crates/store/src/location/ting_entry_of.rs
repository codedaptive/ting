use std::ffi::OsStr;
use std::path::Path;

use super::store_file_for::store_file_for;
use super::ting_db_name::ting_db_name;
use super::without_side_suffix::without_side_suffix;
use super::{
    lock_temp_suffix, search_tier_suffix, seed_staged_search_path, seed_staging_name, TingEntry,
    COLD_SHARD_SUFFIX, DATABASE_FILENAME, ERRORS_LOG_FILE, GITIGNORE_FILENAME, INSTALL_KEY_FILE,
    LOCK_TAKEOVER_SUFFIX, REBUILD_FOLDER, REBUILD_LOCK_FILE, SEARCH_BUILDING_SUFFIX,
    SEARCH_SHARD_SUFFIX, SEARCH_TABLES_SHARD_SUFFIX, WRITER_LOCK_FILE,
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
        INSTALL_KEY_FILE => return Some(TingEntry::Key),
        GITIGNORE_FILENAME => return Some(TingEntry::Gitignore),
        REBUILD_FOLDER => return Some(TingEntry::ScratchFolder),
        ERRORS_LOG_FILE => return Some(TingEntry::File),
        _ if is_lock_helper(name) => return Some(TingEntry::File),
        _ => {}
    }
    let main_file = without_side_suffix(name);
    if Path::new(main_file) == store_file_for(main_file) {
        return Some(if main_file == name { TingEntry::Store } else { TingEntry::StoreSide });
    }
    is_ting_db_or_build_file(main_file).then_some(TingEntry::File)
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

fn is_ting_db_or_build_file(name: &str) -> bool {
    is_ting_db(name)
        || BUILD_SUFFIXES
            .iter()
            .filter_map(|suffix| name.strip_suffix(suffix))
            .any(is_ting_db)
}

fn is_ting_db(name: &str) -> bool {
    ting_db_name(name) || is_seed_file(name)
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
