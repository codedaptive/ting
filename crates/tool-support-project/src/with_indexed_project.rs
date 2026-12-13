//! `with_indexed_project`: the seam from the server's `ProjectHandle` to the tools' `IndexedProject`.

use server_core_projects::projects::project_as_any;
use tool_protocol::ProjectHandle;

use crate::indexed_project::IndexedProject;

/// `answer` applied to the `IndexedProject` behind `handle`, or `None` when the handle is not one
/// (`open_indexed_project` did not open it: another opener's project, such as the server's stand-in). The handle
/// is downcast through `project_as_any`. After `answer` returns, the project's graph error slot is emptied: the
/// project is cached across calls, so a store error an answer met is emptied when the answer returns, so a later
/// call through this seam does not report it. A caller that reports the error takes it inside `answer`. The slot is
/// the project's, not the call's: a call running at the same time on the same handle can have its pending error
/// emptied by this one, and then answers from the neutral values its failed reads returned.
pub fn with_indexed_project<R>(
    handle: &dyn ProjectHandle,
    answer: impl FnOnce(&IndexedProject) -> R,
) -> Option<R> {
    project_as_any(handle).downcast_ref::<IndexedProject>().map(|project| {
        let answered = answer(project);
        let _ = project.graph().take_error();
        answered
    })
}
