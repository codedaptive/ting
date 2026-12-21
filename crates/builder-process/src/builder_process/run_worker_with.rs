use super::pipe_reservations::PipeReservations;
use super::WorkerHooks;
use ::builder::{BuildProgress, WorkerBuilt, WorkerJob, WorkerMessage, WorkerOutcome, WorkerRequest};
use ::index::{IndexOptions, IndexProgress, IndexResult, ProjectIndexError, COLD_BUILD_FILES_PER_BATCH};
use ::shared::git::default_vcs;
use ::watch_sync::classify_store_error;
use ::watcher::project_index::project_scan_config_in;
use std::io::{BufRead, BufReader, Read, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, Weak};
use std::time::Duration;

type Build = fn(
    &Path,
    &Path,
    &IndexOptions<'_>,
    Duration,
    &mut dyn FnMut(&IndexProgress),
    Option<&AtomicBool>,
) -> Result<IndexResult, ProjectIndexError>;

pub fn run_worker_with<R: Read + Send + 'static, W: Write + Send + 'static>(
    stdin: R,
    stdout: W,
    hooks: WorkerHooks,
) -> i32 {
    serve(stdin, stdout, hooks, ::index::build_project_index, || std::process::exit(0))
}

pub(super) fn serve(
    stdin: impl Read + Send + 'static,
    stdout: impl Write + Send,
    hooks: WorkerHooks,
    build: Build,
    exit: impl FnOnce() + Send + 'static,
) -> i32 {
    let (jobs, pending) = mpsc::channel();
    let (fits, answers) = mpsc::channel();
    let pipe = PipeReservations { output: Mutex::new(stdout), answers: Mutex::new(answers) };
    std::thread::spawn(move || {
        let mut running = Weak::<AtomicBool>::new();
        for line in BufReader::new(stdin).split(b'\n').map_while(Result::ok) {
            match serde_json::from_slice(&line) {
                Ok(WorkerRequest::Run { job }) => {
                    let cancel = Arc::new(AtomicBool::new(false));
                    running = Arc::downgrade(&cancel);
                    if jobs.send((job, cancel)).is_err() {
                        return;
                    }
                }
                Ok(WorkerRequest::Stop) => {
                    if let Some(cancel) = running.upgrade() {
                        cancel.store(true, Ordering::Release);
                    }
                }
                Ok(WorkerRequest::Fit { fits: answer }) => {
                    let _ = fits.send(answer);
                }
                Err(_) => continue,
            }
        }
        if running.upgrade().is_some() {
            exit();
        }
    });
    for (job, cancel) in pending {
        if let Some(before) = &hooks.before_job {
            before(&job, &pipe);
        }
        let outcome = cold_build(job, &cancel, build, &mut |progress| {
            let _ = pipe.send(WorkerMessage::Progress { progress: BuildProgress::from(progress) });
        });
        drop(cancel);
        if pipe.send(WorkerMessage::Done { outcome }).is_err() {
            break;
        }
    }
    0
}

fn cold_build(
    job: WorkerJob,
    cancel: &AtomicBool,
    build: Build,
    progress: &mut dyn FnMut(&IndexProgress),
) -> WorkerOutcome {
    let WorkerJob::ColdBuild { root, folder, db_path, busy_timeout_ms, .. } = job;
    let options = IndexOptions {
        files_per_batch: COLD_BUILD_FILES_PER_BATCH,
        scan: folder.map(|name| project_scan_config_in(&root, &name)),
        git: Some(&default_vcs()),
        ..IndexOptions::default()
    };
    let timeout = Duration::from_millis(busy_timeout_ms);
    match catch_unwind(AssertUnwindSafe(|| build(&root, &db_path, &options, timeout, progress, Some(cancel)))) {
        Ok(Ok(result)) => WorkerOutcome::Built { result: WorkerBuilt::from(&result) },
        Ok(Err(e)) => WorkerOutcome::Failed {
            message: classify_store_error(&e.error).message().to_owned(),
            warnings: e.warnings,
        },
        Err(payload) => {
            let message = payload.downcast_ref::<String>().map(String::as_str)
                .or_else(|| payload.downcast_ref::<&str>().copied())
                .unwrap_or("a panic with no message");
            WorkerOutcome::Failed {
                message: format!("the cold build of {} panicked: {message}", root.display()),
                warnings: Vec::new(),
            }
        }
    }
}
