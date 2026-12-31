use super::build::Build;
use super::cold_build::cold_build;
use super::pipe_reservations::PipeReservations;
use super::WorkerHooks;
use ::builder::{BuildProgress, WorkerMessage, WorkerRequest};
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, Weak};

pub(super) fn serve(
    stdin: impl Read + Send + 'static,
    stdout: impl Write + Send,
    _hooks: WorkerHooks,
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
        #[cfg(any(test, feature = "test-support"))]
        if let Some(before) = &_hooks.before_job {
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
