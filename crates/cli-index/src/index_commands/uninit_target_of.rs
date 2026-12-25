use super::UninitTarget;
use ::store::location::{judge_store_file, sidecar_path, StoreFileVerdict, SQLITE_SIDE_SUFFIXES};
use std::path::Path;

pub(crate) fn uninit_target_of(db: &Path) -> UninitTarget {
    if let Ok(metadata) = std::fs::symlink_metadata(db) {
        if metadata.is_file() {
            if metadata.len() == 0 {
                return UninitTarget::NotInitialized;
            }
            if SQLITE_SIDE_SUFFIXES.iter().any(|suffix| holds_pending_side(db, suffix)) {
                return UninitTarget::RemoveUnjudged;
            }
        }
    }
    match judge_store_file(db) {
        StoreFileVerdict::Ting => UninitTarget::Remove,
        StoreFileVerdict::Missing => UninitTarget::NotInitialized,
        verdict @ (StoreFileVerdict::Foreign | StoreFileVerdict::Unknown) => UninitTarget::Kept(verdict),
    }
}

fn holds_pending_side(db: &Path, suffix: &str) -> bool {
    std::fs::symlink_metadata(sidecar_path(db, suffix))
        .is_ok_and(|metadata| !metadata.is_file() || metadata.len() > 0)
}
