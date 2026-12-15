use crate::cold_build_root::cold_build_root;
use crate::source::seed_or_build;
use builder_folder::{index_folder, is_rebuild_in_progress_in};
use builder_holds::{hold_indexed, root_key, HoldKey, ServiceShared};
use builder_protocol::EnsureOutcome;
use builder_registry::project_layer_of;
use builder_seed::is_abandoned_index;
use vcs_worktree::working_copy_root;
use shared_paths::canonical_path;
use shared_git::default_vcs;
use shared_paths::sensitive_path::validate_project_path_with_home;
use std::path::{Path, PathBuf};
use store_location::database_path_in;

/// Makes the index in `folder` (None: the default folder) that answers `project_path` ready. Its root is the nearest
/// folder at or above the path that has an index in that folder or a layer record (`project_layer_of`); with none, the
/// path itself. A layer root with no index of its own is that root, never an indexed ancestor: a registered folder has
/// its own index or an overlay, never another index's (SPEC rule 11). A path that is not a folder answers `none`.
/// Everything below is of that root's index in that folder: its hold, its seed or cold build, its lock files. The
/// builder writes each root's index, and keeps its hold of it, per folder (SPEC rule 39).
///
/// With `CCTING_NO_AUTO_SEED` set to `1` in the service's `env` (read per call, so an operator can flip it live;
/// the fork's `seedingDisabled`), nothing is seeded, cold-built or discarded: a root whose index is not abandoned is
/// held as below, anything else answers `none` (`4fdda779 seed.ts:945`, then `builder/service.ts:161-163`).
///
/// Otherwise, in this order: a root whose seed or cold build is queued or running, or whose abandoned index is being
/// discarded, answers `building` (no hold or open of it can start meanwhile: `hold_root` refuses it). A root with no
/// index that the project-path check refuses (`sensitive_root`) answers `none`; then one a rebuild holds
/// (`is_rebuild_in_progress_in`: another live process's `rebuild.pid`) answers `building` with
/// nothing queued, so no seed lands in a target another process is rebuilding; else, when the nearest folder at or
/// above the root with a layer record has an overlay record, that folder is held, its open building the overlay, and
/// nothing is seeded or cold-built; an index-kind layer, even one nested under a registered overlay, is never held as
/// the overlay and never seeded, and gets its own cold build; else it is seeded from a sibling or cold-built
/// (`seed_or_cold_build`), the cold path running `cold_build_root`'s checks: a failed build and the admission, a
/// rebuild, the discard. An indexed root is held (`hold_indexed`): the open ran, or is queued behind a
/// running job, or another process writes the root (the server opens read-only what is on disk); a rebuild answers
/// `building`.
///
/// An index a killed build left before its schema (`is_abandoned_index`) counts as none when it is the index of the
/// path's own git worktree: the worktree is seeded or cold-built over it, the index discarded only right before the
/// job that replaces it is queued, so a worktree that gets neither keeps it. One that is another root's (an index above
/// the worktree) answers `none` and is left as it is (`4fdda779 seed.ts:983-984`, then `builder/service.ts:162`), as
/// does a worktree the project-path check refuses (`sensitive_root`). An index a killed build left with its schema is
/// not abandoned: it is held like any other, and its catch-up finishes it (SPEC rule 56), where the fork discards any
/// unfinished index.
///
/// The rest of the fork's root choice is not here yet: the session anchor, a git repository nested in an indexed one.
pub fn ensure_root(shared: &ServiceShared, project_path: &str, folder: Option<&str>) -> EnsureOutcome {
    let path = canonical_path(Path::new(project_path));
    if !path.is_dir() {
        return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
    }
    let data_folder = index_folder(folder);
    let has_index = |dir: &Path| database_path_in(dir, data_folder.as_deref()).is_file();
    let state_dir = &shared.options.state_dir;
    let root: PathBuf = path
        .ancestors()
        .find(|dir| has_index(dir) || project_layer_of(state_dir, dir).is_some())
        .unwrap_or(path.as_path())
        .to_path_buf();
    let indexed = has_index(&root).then(|| root.clone());
    let key = HoldKey::of(&root, folder);
    let folder = key.folder.clone();
    let folder = folder.as_deref();
    // The abandoned judgement reads lock files and opens the database: no lock is held across it.
    let abandoned = |root: &Path| is_abandoned_index(root, &|p| is_rebuild_in_progress_in(p, folder), folder);
    if (shared.options.env)("CCTING_NO_AUTO_SEED").as_deref() == Some("1") {
        return match indexed {
            Some(root) if !abandoned(&root) => hold_indexed(shared, &root, key),
            _ => EnsureOutcome::NoIndex { worktree: None, unbuilt: None },
        };
    }
    if shared.lock().building.contains(&key) {
        return EnsureOutcome::Building { root: key.root };
    }
    if indexed.is_none() {
        if sensitive_root(shared, &root) {
            return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
        }
        if is_rebuild_in_progress_in(&root, folder) {
            return EnsureOutcome::Building { root: key.root };
        }
        // The seed's git calls are slow: no lock is held across them.
        return seed_or_cold_build(shared, &root, key, false);
    }
    if abandoned(&root) {
        return ensure_abandoned(shared, &path, &root, key);
    }
    hold_indexed(shared, &root, key)
}

/// The `ensure` of `path` whose index root `root` holds an abandoned index: `none`, the index left as it is, when
/// `root` is not `path`'s git worktree root or the project-path check refuses it (`sensitive_root`); else the
/// worktree is seeded or cold-built over it.
fn ensure_abandoned(shared: &ServiceShared, path: &Path, root: &Path, key: HoldKey) -> EnsureOutcome {
    let own = working_copy_root(&default_vcs(), path).is_some_and(|worktree| root_key(&worktree) == key.root);
    if !own || sensitive_root(shared, root) {
        return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
    }
    seed_or_cold_build(shared, root, key, true)
}

/// Whether the project-path check refuses `root`: a sensitive system directory such as `/`, or a sensitive tree in
/// the service's home such as `.ssh`. Such a root answers `none` with nothing seeded, discarded or queued
/// (`4fdda779 seed.ts:980`, `1019`, `1050`).
fn sensitive_root(shared: &ServiceShared, root: &Path) -> bool {
    validate_project_path_with_home(root, shared.options.home.as_deref()).is_some()
}

/// Seeds `root` from a sibling when `seed_or_build` applies, else its cold build is queued (`cold_build_root`), both
/// in `key`'s folder. `replace_abandoned`: `root` holds its own abandoned index, which either half discards right
/// before it queues.
fn seed_or_cold_build(shared: &ServiceShared, root: &Path, key: HoldKey, replace_abandoned: bool) -> EnsureOutcome {
    seed_or_build(shared, root, key.folder.as_deref(), replace_abandoned)
        .unwrap_or_else(|| cold_build_root(shared, root, key, replace_abandoned, false))
}
