use super::connect_with_hello_line::exchange_hello;
use super::{server_candidates, HeldPort, ReachFailure, ServerConnect, SERVER_HELLO_TIMEOUT};
use crate::daemon::{ensure_state_dir, ServerPaths};
use super::held_port_clock::HeldPortClock;
use super::retry_held_port::retry_held_port;
use crate::http::{probe_http_server, read_http_port};
use crate::local_ipc::LocalStream;
use std::cell::Cell;
use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const RETRY: Duration = Duration::from_millis(25);

enum Found {
    Server(LocalStream),
    Older(PathBuf, String),
    Nothing(Option<String>),
}

pub fn reach_server(
    state_dir: &Path,
    version: &str,
    hello_line: &str,
    replace_older: impl FnOnce(bool) -> bool + Send + 'static,
    start: impl FnOnce(&ServerPaths) -> std::io::Result<()> + Send + 'static,
    held: HeldPort,
    budget: Duration,
) -> Result<LocalStream, ReachFailure> {
    let deadline = Instant::now() + budget;
    let search = Search {
        state_dir: state_dir.to_owned(),
        version: version.to_owned(),
        hello_line: hello_line.to_owned(),
        held,
        deadline,
        budget,
    };
    let (send, receive) = mpsc::channel();
    std::thread::Builder::new()
        .spawn(move || {
            let _ = send.send(search.run(replace_older, start));
        })
        .map_err(|error| ReachFailure::StartFailed { error })?;
    match receive.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        Ok(result) if Instant::now() < deadline => result,
        _ => Err(ReachFailure::NoAnswer { log_file: state_dir.join("server.log"), waited: budget }),
    }
}

pub(super) fn start_if_free(
    paths: &ServerPaths,
    blocked: Option<String>,
    check: &dyn Fn(u16) -> io::Result<()>,
    start: &dyn Fn(&ServerPaths) -> io::Result<()>,
) -> Result<(), ReachFailure> {
    let port = read_http_port(&paths.http_port_file).map_err(|e| ReachFailure::CannotCheck {
        reason: format!("cannot reach the socket or read {} ({e})", paths.http_port_file.display()),
    })?;
    match (port, check(port.unwrap_or(0))) {
        (Some(port), Err(e)) if e.kind() == ErrorKind::AddrInUse => {
            return Err(ReachFailure::PortHeld { port });
        }
        (_, Err(e)) => {
            let name = port.map_or_else(|| "a free port".to_string(), |p| format!("port {p}"));
            return Err(ReachFailure::CannotCheck {
                reason: format!("this process cannot reach the server socket or check {name} ({e})"),
            });
        }
        (_, Ok(())) => {}
    }
    if let Some(reason) = blocked {
        return Err(ReachFailure::CannotCheck { reason });
    }
    start(paths).map_err(|error| ReachFailure::StartFailed { error })
}

struct DeadlineClock(Instant);

impl HeldPortClock for DeadlineClock {
    fn remaining(&self) -> Duration {
        self.0.saturating_duration_since(Instant::now())
    }

    fn wait(&self, pause: Duration) {
        std::thread::sleep(pause);
    }
}

struct Search {
    state_dir: PathBuf,
    version: String,
    hello_line: String,
    deadline: Instant,
    held: HeldPort,
    budget: Duration,
}

impl Search {
    fn remaining(&self) -> Result<Duration, ReachFailure> {
        self.deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()).ok_or_else(|| {
            ReachFailure::NoAnswer { log_file: self.state_dir.join("server.log"), waited: self.budget }
        })
    }

    fn run(
        self,
        replace_older: impl FnOnce(bool) -> bool,
        start: impl FnOnce(&ServerPaths) -> std::io::Result<()>,
    ) -> Result<LocalStream, ReachFailure> {
        let (older, blocked) = match self.try_all()? {
            Found::Server(stream) => return Ok(stream),
            Found::Older(_, theirs) => (Some(theirs), None),
            Found::Nothing(reason) => (None, reason),
        };
        self.remaining()?;
        if blocked.is_none() && !replace_older(older.is_some()) {
            return Err(ReachFailure::StartRefused { state_dir: self.state_dir, older, ours: self.version });
        }
        if let Some(stream) = self.launch(blocked, start)? {
            return Ok(stream);
        }
        loop {
            std::thread::sleep(RETRY.min(self.remaining()?));
            match self.try_all()? {
                Found::Server(stream) => return Ok(stream),
                Found::Older(socket, theirs) => {
                    return Err(ReachFailure::OlderAfterStart { socket, theirs, ours: self.version })
                }
                Found::Nothing(_) => {}
            }
        }
    }

    fn launch(
        &self,
        blocked: Option<String>,
        start: impl FnOnce(&ServerPaths) -> std::io::Result<()>,
    ) -> Result<Option<LocalStream>, ReachFailure> {
        self.remaining()?;
        ensure_state_dir(&self.state_dir)
            .map_err(|error| ReachFailure::StateDirNotCreated { state_dir: self.state_dir.clone(), error })?;
        let paths = ServerPaths::for_state_dir(&self.state_dir)
            .ok_or_else(|| ReachFailure::NoSocketPath { state_dir: self.state_dir.clone() })?;
        self.remaining()?;
        let check = |port| TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map(drop);
        let start = Cell::new(Some(start));
        let start_once = |paths: &ServerPaths| start.take().map_or(Ok(()), |start| start(paths));
        let Err(error) = start_if_free(&paths, blocked, &check, &start_once) else {
            return Ok(None);
        };
        let ReachFailure::PortHeld { port } = error else {
            return Err(error);
        };
        let clock = DeadlineClock(self.deadline);
        let mut attempt = || match self.try_all()? {
            Found::Server(stream) => Ok(Some(stream)),
            Found::Older(socket, theirs) => {
                Err(ReachFailure::OtherVersion { socket, theirs, ours: self.version.clone() })
            }
            Found::Nothing(_) => Ok(None),
        };
        retry_held_port(port, self.held, RETRY, &probe_http_server, &clock, &mut attempt).map(Some)
    }

    fn try_all(&self) -> Result<Found, ReachFailure> {
        let Some(paths) = ServerPaths::for_state_dir(&self.state_dir) else {
            return Ok(Found::Nothing(None));
        };
        let mut blocked = None;
        for socket in server_candidates(&paths) {
            let stream = match LocalStream::connect(&socket) {
                Ok(stream) => stream,
                Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::ConnectionRefused) => continue,
                Err(e) => {
                    blocked = Some(format!("cannot reach the server socket {} ({e})", socket.display()));
                    continue;
                }
            };
            let timeout = SERVER_HELLO_TIMEOUT.min(self.remaining()?);
            match exchange_hello(stream, &self.version, timeout, &self.hello_line) {
                ServerConnect::Connected(stream) => return Ok(Found::Server(stream)),
                ServerConnect::OlderVersion(theirs) => return Ok(Found::Older(socket, theirs)),
                ServerConnect::OtherVersion(theirs) => {
                    return Err(ReachFailure::OtherVersion { socket, theirs, ours: self.version.clone() })
                }
                ServerConnect::Unreachable => {
                    blocked = Some(format!("no Ting hello from the socket at {}", socket.display()));
                }
            }
        }
        Ok(Found::Nothing(blocked))
    }
}
