use crate::lock::take_state_lock;
use crate::options::BuilderProcessOptions;
use crate::pipes::{line_sender, read_lines, ProcessEvent};
use crate::startup::start_until_stopped;
use crate::stop::listen_for_stop;
use builder_protocol::{BuilderPush, BuilderToServer};
use builder_service::BuilderService;
use std::io::{Read, Write};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

/// A builder that started exits zero on every shutdown (4fdda779 main.ts:154-163).
const EXIT_OK: i32 = 0;
/// A startup failure, including a state folder or queue that cannot be claimed, exits with code 2.
const EXIT_NO_START: i32 = 2;

/// Runs the builder on stdin/stdout JSON lines: it listens for its stop signal, then claims `builder.pid`, opens its
/// queue and sends ready; a signal observed before a startup attempt ends startup with no ready sent. The first
/// pipe close or watched stop signal stops forwarding requests and calls `service.stop`: a signal gives zero grace;
/// on close, one source read selects zero if signalled, otherwise `options.exit_grace` (the watcher polls every
/// 50 ms). Later signals do not change that choice (fork shutdown guard and handlers: 4fdda779 main.ts:155,170-172).
/// Replies to requests already
/// read are given the remainder of the same two-second hold-teardown window to drain; they may outlast it
/// (the fork bounds hold teardown at 4fdda779 service.ts:201-202). Then the state lock is dropped and this returns 0
/// (the fork removes its pid file at 4fdda779 main.ts:157-161).
/// A startup failure, a signal handler install among them, logs its reason and returns 2. The state lock is dropped
/// on every return path, before the signal handlers.
///
/// For `<PROGRAM_NAME> builder`, std::process::exit follows in crates/tessera/src/main.rs:4: that exit abandons a job
/// still running.
/// In-process, the job retains the runner's Arc<ServiceShared> and its open queue; BuilderQueue::open refuses a
/// second open here, so a second run on the folder exits 2. Another process is kept
/// off by the queue's heartbeating three-second drain lease, which can lapse if heartbeats
/// stop. A busy hold retaining writer.pid is left held until process exit; a cold build releases its own rebuild.pid
/// when it ends.
pub fn run_builder<R, W>(stdin: R, stdout: W, options: BuilderProcessOptions) -> i32
where
    R: Read + Send + 'static,
    W: Write + Send + 'static,
{
    let log = options.service.log.clone();
    let state_dir = options.service.state_dir.clone();
    // Owner-only, as the state folder holds builder.pid and the queue. On Windows its protected, inheritable DACL is
    // what the files and folders created later under it rely on, the registry folders among them.
    // A folder that already exists keeps its mode or ACL.
    #[cfg(windows)]
    let made = ccsrv_lock::owner_only::create_owner_only_dir_all(&state_dir);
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
    // Before builder.pid, as the fork registers its handlers before writing its pid file (4fdda779
    // main.ts:171-174): no signal can land between the claim and the handler.
    // Kept whole: a tuple drops its watcher before its handlers.
    let listening = match listen_for_stop(options.stop_signal, events.clone()) {
        Ok(listening) => listening,
        Err(why) => {
            log(&why);
            return EXIT_NO_START;
        }
    };
    let lock = match take_state_lock(&state_dir) {
        Ok(lock) => lock,
        Err(why) => {
            log(&why);
            return EXIT_NO_START;
        }
    };
    let mut service_options = options.service;
    service_options.send = line_sender(stdout, events.clone());
    let send = service_options.send.clone();
    let start = || BuilderService::start(service_options.clone());
    // The queue-busy wait is a Tessera-only step; the fork handles a startup signal because its handlers are
    // registered before it starts (4fdda779 main.ts:165-175), and `start_until_stopped` ends this wait on one.
    let service = match start_until_stopped(start, &heard, options.queue_busy_wait, options.queue_retry) {
        Ok(Some(service)) => Arc::new(service),
        Ok(None) => return EXIT_OK,
        Err(e) => {
            log(&format!("cannot start the index builder: {e}"));
            return EXIT_NO_START;
        }
    };
    send(&BuilderToServer::Push(BuilderPush::Ready { pid: std::process::id() }));
    let reader =
        std::thread::Builder::new().name("tessera-builder-stdin".into()).spawn(move || read_lines(stdin, &events));
    if let Err(e) = reader {
        log(&format!("cannot read the server's requests: {e}"));
        return EXIT_NO_START;
    }

    let (lines, inbox) = mpsc::channel();
    let (served, serving_done) = mpsc::channel();
    let serving = service.clone();
    std::thread::spawn(move || {
        serving.serve(inbox);
        drop(serving);
        let _ = served.send(());
    });
    let mut grace = options.exit_grace;
    for event in heard.iter() {
        match event {
            ProcessEvent::Line(line) => {
                if lines.send(line).is_err() {
                    break;
                }
            }
            // The fork's first shutdown chooses the grace (4fdda779 main.ts:155,170-172). Here the watcher polls
            // every 50 ms, so read the source once on close: a recorded signal selects zero even before a poll;
            // a signal after this read cannot change the chosen grace.
            ProcessEvent::Closed => {
                if (listening.2)() {
                    grace = Duration::ZERO;
                }
                break;
            }
            ProcessEvent::Signalled => {
                grace = Duration::ZERO;
                break;
            }
        }
    }
    drop(lines);
    let teardown_deadline = service.stop(grace);
    let _ = serving_done.recv_timeout(teardown_deadline.saturating_duration_since(Instant::now()));
    drop(lock);
    EXIT_OK
}
