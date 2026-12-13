//! Projects on demand (spec item 2): the table of open projects a server holds, each opened when a call needs it
//! and closed after it has gone unused for the idle timeout (10 minutes) unless its root is pinned
//! (`set_pin_check`), or when a client asks for its release, pinned or not.
//! The project handle is a trait: the server serves `::tool_support::project::IndexedProject` (opened by
//! `::tool_support::project::open_indexed_project`, given by the CLI), and the stand-in `FakeProject` serves the tests.
//! Rows are keyed by canonical root and data folder (spec rule 39): `open_in` opens a request's folder, `open` the
//! server's own, and a table opens another folder only with `with_opener_in`. A table may tell a hook the root and
//! folder of each row it lets go of (`with_release_hook_in`): the server's releases the root from the index
//! builder, in that folder. `release_fenced_in` lets go of a root and folder and opens none of them until its work is done
//! (the server's `uninit`, as spec rule 40 asks; its `index`, by its own choice, keeping a rebuild off a held
//! index).

mod fake_project;
pub mod open_fake_project;
mod open_project;
mod open_projects;
mod open_projects_close_idle;
mod open_projects_folder_key;
mod open_projects_open_in;
mod open_projects_release_fenced_in;
mod open_projects_release_in;
mod open_projects_with_open_hook;
pub mod project_as_any;
mod project_handle;
mod project_idle_env;
pub mod project_idle_timeout;
mod project_table;
pub mod spawn_idle_closer;
pub use fake_project::FakeProject;
pub use open_fake_project::open_fake_project;
use open_project::OpenProject;
pub use open_projects::OpenProjects;
pub use open_projects_folder_key::folder_key;
pub use project_as_any::project_as_any;
pub use project_handle::ProjectHandle;
pub use project_handle::ProjectOpener;
pub use project_handle::ProjectOpenerIn;
pub use project_idle_env::PROJECT_IDLE_ENV;
pub use project_idle_timeout::project_idle_timeout;
use project_table::ProjectTable;
pub use spawn_idle_closer::spawn_idle_closer;
