use super::{connect_with_hello_line, server_candidates, ReachFailure, ServerConnect, SERVER_HELLO_TIMEOUT};
use crate::daemon::{ensure_state_dir, ServerPaths};
use crate::local_ipc::LocalStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const RETRY: Duration = Duration::from_millis(25);

enum Found {
    Server(LocalStream),
    Older(PathBuf, String),
    Nothing,
}

pub fn reach_server(
    state_dir: &Path,
    version: &str,
    hello_line: &str,
    replace_older: impl FnOnce(bool, Duration) -> bool + Send + 'static,
    start: impl FnOnce(&ServerPaths) -> std::io::Result<()> + Send + 'static,
    budget: Duration,
) -> Result<LocalStream, ReachFailure> {
    let deadline = Instant::now() + budget;
    let search = Search {
        state_dir: state_dir.to_owned(),
        version: version.to_owned(),
        hello_line: hello_line.to_owned(),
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

struct Search {
    state_dir: PathBuf,
    version: String,
    hello_line: String,
    deadline: Instant,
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
        replace_older: impl FnOnce(bool, Duration) -> bool,
        start: impl FnOnce(&ServerPaths) -> std::io::Result<()>,
    ) -> Result<LocalStream, ReachFailure> {
        let older = match self.try_all()? {
            Found::Server(stream) => return Ok(stream),
            Found::Older(_, theirs) => Some(theirs),
            Found::Nothing => None,
        };
        if !replace_older(older.is_some(), self.remaining()?) {
            return Err(ReachFailure::StartRefused { state_dir: self.state_dir, older, ours: self.version });
        }
        self.launch(start)?;
        loop {
            std::thread::sleep(RETRY.min(self.remaining()?));
            match self.try_all()? {
                Found::Server(stream) => return Ok(stream),
                Found::Older(socket, theirs) => {
                    return Err(ReachFailure::OlderAfterStart { socket, theirs, ours: self.version })
                }
                Found::Nothing => {}
            }
        }
    }

    fn launch(&self, start: impl FnOnce(&ServerPaths) -> std::io::Result<()>) -> Result<(), ReachFailure> {
        self.remaining()?;
        ensure_state_dir(&self.state_dir)
            .map_err(|error| ReachFailure::StateDirNotCreated { state_dir: self.state_dir.clone(), error })?;
        let paths = ServerPaths::for_state_dir(&self.state_dir)
            .ok_or_else(|| ReachFailure::NoSocketPath { state_dir: self.state_dir.clone() })?;
        self.remaining()?;
        start(&paths).map_err(|error| ReachFailure::StartFailed { error })
    }

    fn try_all(&self) -> Result<Found, ReachFailure> {
        let Some(paths) = ServerPaths::for_state_dir(&self.state_dir) else {
            return Ok(Found::Nothing);
        };
        for socket in server_candidates(&paths) {
            let timeout = SERVER_HELLO_TIMEOUT.min(self.remaining()?);
            match connect_with_hello_line(&socket, &self.version, timeout, &self.hello_line) {
                ServerConnect::Connected(stream) => return Ok(Found::Server(stream)),
                ServerConnect::OlderVersion(theirs) => return Ok(Found::Older(socket, theirs)),
                ServerConnect::OtherVersion(theirs) => {
                    return Err(ReachFailure::OtherVersion { socket, theirs, ours: self.version.clone() })
                }
                ServerConnect::Unreachable => {}
            }
        }
        Ok(Found::Nothing)
    }
}
