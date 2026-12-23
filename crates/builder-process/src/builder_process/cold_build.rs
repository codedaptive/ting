use super::build::Build;
use ::builder::{BuildFailure, WorkerBuilt, WorkerJob, WorkerOutcome};
use ::index::IndexProgress;
use ::shared::git::default_vcs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

pub(super) fn cold_build(
    job: WorkerJob,
    cancel: &AtomicBool,
    build: Build,
    progress: &mut dyn FnMut(&IndexProgress),
) -> WorkerOutcome {
    let WorkerJob::ColdBuild { root, folder, db_path, busy_timeout_ms, .. } = job;
    let vcs = default_vcs();
    let options = ::builder::cold_build_options(&root, folder.as_deref(), &vcs);
    let timeout = Duration::from_millis(busy_timeout_ms);
    match catch_unwind(AssertUnwindSafe(|| {
        build(&root, &db_path, &options, timeout, progress, Some(cancel))
    })) {
        Ok(Ok(result)) => WorkerOutcome::Built { result: WorkerBuilt::from(&result) },
        Ok(Err(error)) => {
            let BuildFailure { message, warnings } = ::builder::build_failure_of(&error);
            WorkerOutcome::Failed { message, warnings }
        }
        Err(payload) => WorkerOutcome::Failed {
            message: format!(
                "the cold build of {} panicked: {}",
                root.display(),
                ::builder::panic_message(&*payload),
            ),
            warnings: Vec::new(),
        },
    }
}
