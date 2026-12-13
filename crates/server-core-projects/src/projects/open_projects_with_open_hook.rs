//! `OpenProjects::with_open_hook`.

use super::{OpenProjects, ProjectOpenerIn};
use std::path::Path;
use std::sync::Arc;

impl OpenProjects {
    /// This table, telling `hook` the canonical root of each project before `open` or `open_in` opens a root the
    /// table does not hold in the server's own data folder (not for one it already holds there, and never for a
    /// row in another folder). The hook runs outside the table's lock, so a slow hook holds up only the call that
    /// opens that root; the server's hook asks the index builder to catch up a stale layer.
    pub fn with_open_hook(self, hook: Arc<dyn Fn(&Path) + Send + Sync>) -> OpenProjects {
        OpenProjects {
            open_hook: Some(hook),
            ..self
        }
    }

    /// This table, opening with `opener` a project a request names in a data folder other than the server's own
    /// (`open_in`); without one such an open is refused.
    pub fn with_opener_in(self, opener: ProjectOpenerIn) -> OpenProjects {
        OpenProjects {
            opener_in: Some(opener),
            ..self
        }
    }

    /// This table, telling `hook` the canonical root and folder key (None: the server's own data folder;
    /// Some(name): another) of each row it lets go of: closed for being idle (`close_idle`), at shutdown
    /// (`close_all`), or on a client's request (`release`, `release_in`, which tell it whether or not the table
    /// held the row, since what the hook lets go of may hold it beyond the table). The hook runs outside the
    /// table's lock, after the table's reference to the project has been dropped.
    pub fn with_release_hook_in(
        self,
        hook: Arc<dyn Fn(&Path, Option<&str>) + Send + Sync>,
    ) -> OpenProjects {
        OpenProjects {
            release_hook: Some(hook),
            ..self
        }
    }

    /// Sets the check `close_idle` asks whether a canonical root is pinned; a pinned project is never closed for
    /// being idle, while `release` and `close_all` still close it. The fork's `projectRootPinned`
    /// (`src/mcp/tools.ts`), whose registry read the server's check makes. The check is set once: true the first
    /// time, false after, and the first check stays. With none set, no root is pinned.
    pub fn set_pin_check(&self, check: Arc<dyn Fn(&Path) -> bool + Send + Sync>) -> bool {
        self.pin_check.set(check).is_ok()
    }
}
