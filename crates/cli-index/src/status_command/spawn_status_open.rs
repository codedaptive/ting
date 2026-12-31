use super::open_failure::OpenFailure;
use super::read_facts::read_facts;
use super::retry_while_busy::retry_while_busy;
use super::status_facts::StatusFacts;
use ::server_core::anchor::status_stamp_of;
use ::server_core::deadline::spawn_read;
use ::server_core::projects::{project_as_any, ProjectHandle, StatusProject};
use ::server_core::protocol::CliCommandCall;
use ::store::StateRead;
use std::sync::{atomic::AtomicBool, mpsc::Receiver, Arc};
use std::time::Duration;

type Opened = (Arc<dyn ProjectHandle>, StateRead<StatusFacts>);

pub(super) fn spawn_status_open(
    call: &CliCommandCall<'_>,
    building: bool,
) -> (Receiver<Result<Opened, OpenFailure>>, Arc<AtomicBool>) {
    let projects = call.projects.clone();
    let path = call.index_root.clone();
    let name = call.request.folder.clone();
    let index_built = call.index_built;
    let registry = call.status_registry.clone();
    let deadline = call.deadline.clone();
    let since = std::time::Instant::now().checked_sub(deadline.elapsed());
    let seen_busy = Arc::new(AtomicBool::new(false));
    let worker_busy = Arc::clone(&seen_busy);
    let project = spawn_read(move || {
        let folder = name.as_deref();
        if building
            && !since.is_some_and(|since| projects.opened_status_since(&path, folder, since))
            && !index_built.unwrap_or_else(|| projects.status_index_built_in(&path, folder).unwrap_or(true))
        {
            return Err(OpenFailure::Building);
        }
        retry_while_busy(
            &deadline,
            || std::thread::sleep(Duration::from_millis(10)),
            || {
                let stamp = status_stamp_of(registry.as_deref(), &path, folder);
                let handle = match projects.open_status_in(&path, folder, stamp) {
                    Ok(Some(handle)) => handle,
                    Ok(None) => return Err(OpenFailure::Fenced),
                    Err(_) if building => return Err(OpenFailure::Building),
                    Err(error) if error.busy => return Err(OpenFailure::Busy),
                    Err(error) => return Err(OpenFailure::Error(error.message)),
                };
                let read = project_as_any(handle.as_ref()).downcast_ref::<StatusProject>()
                    .ok_or_else(|| format!("the project at {} is not an indexed project", path.display()))
                    .map_err(OpenFailure::Error)
                    .and_then(|project| read_facts(project, &path, folder))?;
                Ok((handle, read))
            },
            |failure| matches!(failure, OpenFailure::Busy),
            &worker_busy,
        )
        .unwrap_or(Err(OpenFailure::Busy))
    });
    (project, seen_busy)
}
