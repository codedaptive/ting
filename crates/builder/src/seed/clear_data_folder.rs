use std::fs::{self, DirEntry};
use std::io::{self, ErrorKind};
use std::path::Path;

use ::store::location::{ting_entry_of, TingEntry};

use ::index::project_index::clear_rebuild_folder;
use super::foreign_store_names::foreign_store_names;

pub(super) fn clear_data_folder(dir: &Path) -> bool {
    let Ok(foreign) = foreign_store_names(dir) else {
        return false;
    };
    let Ok(entries) = fs::read_dir(dir).and_then(|entries| entries.collect::<io::Result<Vec<_>>>()) else {
        return false;
    };
    let mut removals: Vec<_> = entries
        .iter()
        .filter_map(|entry| {
            let name = entry.file_name();
            let kind = ting_entry_of(&name)?;
            let kept = foreign.contains(&name) || (kind == TingEntry::Key && !foreign.is_empty());
            if kept {
                return None;
            }
            Some((removal_turn(kind)?, kind, entry))
        })
        .collect();
    removals.sort_by_key(|(turn, ..)| *turn);
    removals.into_iter().all(|(_, kind, entry)| clear_entry(entry, kind))
}

fn removal_turn(kind: TingEntry) -> Option<u8> {
    match kind {
        TingEntry::File | TingEntry::ScratchFolder => Some(0),
        TingEntry::StoreSide => Some(1),
        TingEntry::Store => Some(2),
        TingEntry::Key => Some(3),
        TingEntry::Lock | TingEntry::Gitignore => None,
    }
}

fn clear_entry(entry: &DirEntry, kind: TingEntry) -> bool {
    if kind == TingEntry::ScratchFolder {
        return clear_rebuild_folder(&entry.path()).is_ok();
    }
    let removed = entry.file_type().and_then(|found| {
        if found.is_file() || found.is_symlink() {
            fs::remove_file(entry.path())
        } else {
            Ok(())
        }
    });
    !removed.is_err_and(|error| error.kind() != ErrorKind::NotFound)
}
