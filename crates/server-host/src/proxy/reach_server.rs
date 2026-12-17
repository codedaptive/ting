//! Reaching the machine server, or starting it, and saying why when neither works.

use super::connect_with_hello_line::exchange_hello;
use super::{server_candidates, ReachFailure, ServerConnect, SERVER_HELLO_TIMEOUT};
use crate::daemon::ensure_state_dir;
use crate::daemon::ServerPaths;
use crate::http::{probe_http_server, read_http_port, HttpProbe};
use crate::local_ipc::LocalStream;
use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long a launcher waits for a server it started to answer, and how often it tries meanwhile (the
/// fork's `DAEMON_CONNECT_BUDGET_MS` and retry delay).
const START_BUDGET: Duration = Duration::from_secs(6);
const RETRY: Duration = Duration::from_millis(25);

/// What one round over the candidate sockets found: a connection, or the socket and version of a server
/// that answered with an older or another version.
enum Found {
    Server(LocalStream),
    Older(PathBuf, String),
    Other(PathBuf, String),
    Nothing(Option<String>),
}

/// A connection to the server of `state_dir`, of exactly `version`, with `hello_line` sent, or why there is
/// none. As the fork's launcher: try every candidate socket. A server of another version that is not older
/// ends the search at once: nothing is ever piped through it. When an older one answers, or none does,
/// `replace_older` is asked first (with whether an older one answered; it stops one of an older release and
/// returns whether a server may be started now). Start only for absent or refused sockets and a free
/// port, then retry the sockets every 25 ms for up to 6 seconds.
pub fn reach_server(
    state_dir: &Path,
    version: &str,
    hello_line: &str,
    replace_older: &dyn Fn(bool) -> bool,
    start: &dyn Fn(&ServerPaths) -> std::io::Result<()>,
) -> Result<LocalStream, ReachFailure> {
    let other = |socket: PathBuf, theirs: String| ReachFailure::OtherVersion { socket, theirs, ours: version.into() };
    let (older_answered, blocked) = match try_all(state_dir, version, hello_line) {
        Found::Server(stream) => return Ok(stream),
        Found::Other(socket, theirs) => return Err(other(socket, theirs)),
        Found::Older(..) => (true, None),
        Found::Nothing(reason) => (false, reason),
    };
    if blocked.is_none() && !replace_older(older_answered) {
        return Err(ReachFailure::StartRefused { state_dir: state_dir.into(), older_answered });
    }
    ensure_state_dir(state_dir)
        .map_err(|error| ReachFailure::StateDirNotCreated { state_dir: state_dir.into(), error })?;
    let paths = ServerPaths::for_state_dir(state_dir)
        .ok_or_else(|| ReachFailure::NoSocketPath { state_dir: state_dir.into() })?;
    let missing = blocked.is_none();
    let check = |port| TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map(drop);
    if let Err(error) = start_if_free(&paths, blocked, &check, start) {
        // The winning server binds its port before its socket. A bounded HTTP probe waits for
        // the accept loop, which starts after socket setup. Never start a child on this path.
        if let ReachFailure::PortHeld { port } = error {
            if missing && matches!(probe_http_server(port), HttpProbe::Serves { .. }) {
                match try_all(state_dir, version, hello_line) {
                    Found::Server(stream) => return Ok(stream),
                    Found::Older(socket, theirs) | Found::Other(socket, theirs) => return Err(other(socket, theirs)),
                    Found::Nothing(_) => {}
                }
            }
        }
        return Err(error);
    }
    let deadline = Instant::now() + START_BUDGET;
    while Instant::now() < deadline {
        std::thread::sleep(RETRY);
        match try_all(state_dir, version, hello_line) {
            Found::Server(stream) => return Ok(stream),
            Found::Older(socket, theirs) => {
                return Err(ReachFailure::OlderAfterStart { socket, theirs, ours: version.into() })
            }
            Found::Other(socket, theirs) => return Err(other(socket, theirs)),
            Found::Nothing(_) => {}
        }
    }
    Err(ReachFailure::NoAnswer { log_file: paths.log_file, waited: START_BUDGET })
}

/// A failed connect cannot prove the port is free. Test the same bind the server needs, including
/// port zero on first use. Racing children still have to win that bind for themselves.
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

/// One round over the state dir's candidate sockets; a state dir that does not exist yet has none.
fn try_all(state_dir: &Path, version: &str, hello_line: &str) -> Found {
    let Some(paths) = ServerPaths::for_state_dir(state_dir) else {
        return Found::Nothing(None);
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
        match exchange_hello(stream, version, SERVER_HELLO_TIMEOUT, hello_line) {
            ServerConnect::Connected(stream) => return Found::Server(stream),
            ServerConnect::OlderVersion(theirs) => return Found::Older(socket, theirs),
            ServerConnect::OtherVersion(theirs) => return Found::Other(socket, theirs),
            ServerConnect::Unreachable => {
                blocked = Some(format!("no Ting hello from the socket at {}", socket.display()));
            }
        }
    }
    Found::Nothing(blocked)
}
