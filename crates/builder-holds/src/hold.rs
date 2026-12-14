use builder_folder::folder_key;
use builder_protocol::BuilderFreshness;
use search_writer::SearchWriter;
use shared_paths::canonical_path;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;
use store_handle::Store;
use watch_sync_driver::WatchSync;

/// A held root: its index open for writing (`store`) with its search sidecar's writer (`search`), `writer.pid` this
/// process's (`owner`), and the watcher whose change sets queue `watch-sync` jobs (`watch`). Keyed in the service by
/// its canonical root and its index folder (`HoldKey`), which are also the root and folder its jobs are queued under.
/// A `WatchSync` stops its threads when its last
/// handle is dropped, which waits for the driver, so a hold with a watcher is never dropped under the service's lock:
/// `release_root` and `stop` take the watcher out first and stop it with the lock released (`stop_watch`).
pub struct Hold {
    /// Tells this hold from a later hold of the same root, so a job or a waiter of a released one never acts on it.
    pub generation: u64,
    pub phase: HoldPhase,
    pub store: Option<Arc<Store>>,
    /// The search sidecar writer of `store`, opened before the hold's first sync write (`take_hold_search`, with
    /// `open_hold_search`) and kept for the next; a sync job takes it out while it runs. Dropped, closing it, when the
    /// hold is released or a failed sidecar call made the builder discard the sidecar (`settle_search`).
    pub search: Option<SearchWriter>,
    /// Shared so a re-arm can run with the service's lock released (`rearm_watch`).
    pub watch: Option<Arc<WatchSync>>,
    pub owner: bool,
    /// A release has begun: no new job is queued for the hold, and the jobs still queued refuse to run.
    pub closed: bool,
    /// The first catch-up has run ok; a root another process owns counts as caught up.
    pub caught_up: bool,
    /// The first catch-up failed for good or could not be queued: the next `ensure` of the root queues it
    /// again (`queue_owed_catch_up`).
    pub catch_up_owed: bool,
    /// The last freshness pushed, so an unchanged state is not pushed again.
    pub(crate) last_pushed: Option<BuilderFreshness>,
}

impl Hold {
    /// A hold whose `open` job has just been queued.
    pub fn opening(generation: u64) -> Hold {
        Hold {
            generation,
            phase: HoldPhase::Opening,
            store: None,
            search: None,
            watch: None,
            owner: false,
            closed: false,
            caught_up: false,
            catch_up_owed: false,
            last_pushed: None,
        }
    }
}

/// One root's index in one folder: `root` as `root_key` names it, and the folder name the request carried as
/// `folder_key` gives it (None for the default folder). One root's indexes under two folder names have two keys, so they never share a hold.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HoldKey {
    pub root: String,
    pub folder: Option<String>,
}

impl HoldKey {
    /// `root` by `root_key`, however it is spelled, and `folder` by `folder_key` (trimmed; blank, or a name that
    /// resolves to the default folder's, is the default folder, None).
    pub fn of(root: &Path, folder: Option<&str>) -> HoldKey {
        HoldKey { root: root_key(root), folder: folder_key(root, folder) }
    }
}

/// A hold's open: its `open` job is queued or running; it ran and the root is this process's to write; another
/// live process owns `writer.pid`, so the hold serves no writes and tries again at `next_try`; or the open failed
/// (the message is the caller's answer, and the hold is dropped by the next hold of the root).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HoldPhase {
    Opening,
    Held,
    Foreign { next_try: Instant },
    Failed(String),
}

/// The fork's `canonicalProjectRoot`: the root's real path (made absolute, links followed where it exists), as
/// text. Holds are keyed by it with their folder (`HoldKey`), jobs are queued under it, and replies and pushes name a
/// root by it.
pub fn root_key(root: &Path) -> String {
    canonical_path(root).to_string_lossy().into_owned()
}
