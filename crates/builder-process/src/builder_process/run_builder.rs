use std::io::{Read, Write};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::exit_idle::EXIT_IDLE;
use super::exit_job_deadline::EXIT_JOB_DEADLINE;
use super::idle_remaining::idle_remaining;
use super::line_sender::line_sender;
use super::listen_for_stop::listen_for_stop;
use super::process_event::ProcessEvent;
use super::read_lines::read_lines;
use super::start_until_stopped::start_until_stopped;
use super::take_state_lock::take_state_lock;
use super::BuilderProcessOptions;
use ::builder::BuilderPush;
use ::builder::BuilderService;
use ::builder::BuilderToServer;

#[path = "request_inbox.rs"]
mod request_inbox;
#[cfg(test)]
#[path = "request_inbox_tests.rs"]
mod request_inbox_tests;
use request_inbox::RequestInbox;

const EXIT_OK: i32 = 0;
const EXIT_NO_START: i32 = 2;

pub fn run_builder<R, W>(stdin: R, stdout: W, options: BuilderProcessOptions) -> i32
where
    R: Read + Send + 'static,
    W: Write + Send + 'static,
{
    let log = options.service.log.clone();
    let state_dir = options.service.state_dir.clone();
    #[cfg(windows)]
    let made = host_lock::owner_only::create_owner_only_dir_all(&state_dir);
    #[cfg(not(windows))]
    let made = {
        let mut dir_builder = std::fs::DirBuilder::new();
        dir_builder.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut dir_builder, 0o700);
        dir_builder.create(&state_dir)
    };
    if let Err(e) = made {
        log(&format!("cannot make the state folder {}: {e}", state_dir.display()));
        return EXIT_NO_START;
    }
    let (events, heard) = mpsc::channel();
    let listening = match listen_for_stop(options.stop_signal, events.clone()) {
        Ok(listening) => listening,
        Err(why) => {
            log(&why);
            return EXIT_NO_START;
        }
    };
    let lock = match take_state_lock(&state_dir, &*options.service.fault_log) {
        Ok(lock) => lock,
        Err(why) => {
            log(&why);
            return EXIT_NO_START;
        }
    };
    let now = i64::try_from(options.service.clock.now_ms()).unwrap_or(i64::MAX);
    if let Err(e) = ::builder::end_stale_registry_jobs(&state_dir, now) {
        log(&format!("could not end the stale jobs in {}: {e}", state_dir.display()));
    }
    let mut service_options = options.service;
    service_options.send = line_sender(stdout, events.clone());
    let send = service_options.send.clone();
    let start = || BuilderService::start(service_options.clone());
    let service = match start_until_stopped(start, &heard, options.queue_busy_wait, options.queue_retry) {
        Ok(Some(service)) => Arc::new(service),
        Ok(None) => return EXIT_OK,
        Err(e) => {
            log(&format!("cannot start the index builder: {e}"));
            return EXIT_NO_START;
        }
    };
    send(&BuilderToServer::Push(BuilderPush::Ready { pid: std::process::id() }));
    let reader = std::thread::Builder::new().name("tessera-builder-stdin".into()).spawn(move || read_lines(stdin, &events));
    if let Err(e) = reader {
        log(&format!("cannot read the server's requests: {e}"));
        return EXIT_NO_START;
    }

    let mut inbox = RequestInbox::default();
    let (grace, exit) = forward_events(&heard, &mut inbox, &service, options.exit_grace, options.idle_exit, &*listening.2);
    let serving = inbox.close();
    let teardown_deadline = service.stop(grace);
    for done in serving {
        let _ = done.recv_timeout(teardown_deadline.saturating_duration_since(Instant::now()));
    }
    drop(lock);
    exit
}

fn forward_events(
    heard: &mpsc::Receiver<ProcessEvent>,
    inbox: &mut RequestInbox,
    service: &Arc<BuilderService>,
    grace: Duration,
    idle_exit: Duration,
    signalled: &dyn Fn() -> bool,
) -> (Duration, i32) {
    let start = |lines, served: mpsc::Sender<()>| {
        let serving = service.clone();
        std::thread::spawn(move || {
            serving.serve(lines);
            drop(serving);
            let _ = served.send(());
        });
    };
    let poll = Duration::from_millis(50);
    loop {
        if service.deadline_exit().is_some() {
            return (Duration::ZERO, EXIT_JOB_DEADLINE);
        }
        let left = inbox.remaining(service.is_idle(), Instant::now(), idle_exit, poll);
        if left == Some(Duration::ZERO) && service.is_idle() {
            return (Duration::ZERO, EXIT_IDLE);
        }
        match heard.recv_timeout(left.unwrap_or(poll).min(poll)) {
            Ok(ProcessEvent::Line(line)) => {
                if !inbox.forward(line, start) {
                    return (grace, EXIT_OK);
                }
            }
            Ok(ProcessEvent::Closed) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                return (if signalled() { Duration::ZERO } else { grace }, EXIT_OK);
            }
            Ok(ProcessEvent::Signalled) => return (Duration::ZERO, EXIT_OK),
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
        }
    }
}
