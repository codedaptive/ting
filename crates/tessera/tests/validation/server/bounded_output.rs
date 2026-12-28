// codechi:test rit
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

pub(crate) const LIMIT: Duration = Duration::from_secs(120);
const POLL: Duration = Duration::from_millis(20);
type Buffer = Arc<Mutex<Vec<u8>>>;
type Worker = JoinHandle<io::Result<()>>;

pub(crate) fn bounded_output(command: &mut Command, input: Option<&[u8]>, limit: Duration) -> Output {
    try_bounded_output(command, input, limit).unwrap_or_else(|evidence| panic!("{evidence}"))
}

pub(crate) fn try_bounded_output(
    command: &mut Command,
    input: Option<&[u8]>,
    limit: Duration,
) -> Result<Output, String> {
    let line = std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|part| part.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ");
    let state = command
        .get_envs()
        .find(|(key, _)| *key == "CCTING_STATE_DIR")
        .and_then(|(_, value)| value.map(PathBuf::from));
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    if input.is_some() {
        command.stdin(Stdio::piped());
    }
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    let since = SystemTime::now();
    let mut run = Run::new(command.get_current_dir(), true);
    let mut child = command.spawn().map_err(|e| format!("spawn `{line}`: {e}"))?;
    if let Err(error) = run.capture(&mut child, input) {
        kill_and_reap(&mut child, true);
        return Err(format!("capture `{line}`: {error}"));
    }
    let status = run.wait(&mut child, &line, state.as_deref(), since, limit)?;
    Ok(Output {
        status,
        stdout: take(&run.stdout),
        stderr: take(&run.stderr),
    })
}

pub(crate) fn bounded_wait(
    child: &mut Child,
    command_line: &str,
    folder: &Path,
    state: Option<&Path>,
    since: SystemTime,
    limit: Duration,
) -> ExitStatus {
    Run::new(Some(folder), false)
        .wait(child, command_line, state, since, limit)
        .unwrap_or_else(|evidence| panic!("{evidence}"))
}

struct Run {
    started: Instant,
    group: bool,
    folder: PathBuf,
    stdout: Buffer,
    stderr: Buffer,
    workers: Vec<Worker>,
}

impl Run {
    fn new(folder: Option<&Path>, group: bool) -> Self {
        Self {
            started: Instant::now(),
            group,
            folder: folder.map(Path::to_owned).unwrap_or_else(|| std::env::current_dir().unwrap_or_default()),
            stdout: Buffer::default(),
            stderr: Buffer::default(),
            workers: Vec::new(),
        }
    }

    fn capture(&mut self, child: &mut Child, input: Option<&[u8]>) -> io::Result<()> {
        self.workers.push(drain(child.stdout.take().unwrap(), self.stdout.clone())?);
        self.workers.push(drain(child.stderr.take().unwrap(), self.stderr.clone())?);
        if let (Some(bytes), Some(mut stdin)) = (input, child.stdin.take()) {
            let bytes = bytes.to_vec();
            self.workers.push(thread::Builder::new().spawn(move || match stdin.write_all(&bytes) {
                Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
                result => result,
            })?);
        }
        Ok(())
    }

    fn wait(
        &mut self,
        child: &mut Child,
        command_line: &str,
        state: Option<&Path>,
        _since: SystemTime,
        limit: Duration,
    ) -> Result<ExitStatus, String> {
        let exit = loop {
            match child.try_wait() {
                Ok(None) if self.started.elapsed() < limit => thread::sleep(POLL),
                Ok(status) => break status,
                Err(error) => {
                    kill_and_reap(child, self.group);
                    return Err(format!("wait `{command_line}`: {error}"));
                }
            }
        };
        if let Some(status) = exit.filter(|_| self.pipes_done(self.started, limit)) {
            for worker in self.workers.drain(..) {
                worker
                    .join()
                    .map_err(|_| format!("pipe worker panicked: `{command_line}`"))?
                    .map_err(|e| format!("pipe for `{command_line}`: {e}"))?;
            }
            return Ok(status);
        }
        let elapsed = self.started.elapsed();
        kill_and_reap(child, self.group);
        let mut evidence = format!(
            "bounded_output: `{command_line}` in {} did not finish within {limit:?}; killed after \
             {elapsed:?} elapsed (pid {})",
            self.folder.display(), child.id()
        );
        if exit.is_some() {
            evidence.push_str("; pipes still open after exit");
        }
        #[cfg(unix)]
        if let Some(state) = state {
            let stop = || super::stop_servers::stop_servers_of(state, _since);
            if std::panic::catch_unwind(stop).is_err() {
                evidence.push_str("; server cleanup failed");
            }
        }
        let stderr = self.stderr_so_far(child);
        Err(format!("{evidence}\nstderr so far:\n{stderr}\n{}", log_tail(state)))
    }

    fn pipes_done(&self, start: Instant, limit: Duration) -> bool {
        while !self.workers.iter().all(Worker::is_finished) {
            if start.elapsed() >= limit {
                return false;
            }
            thread::sleep(POLL);
        }
        true
    }

    fn stderr_so_far(&mut self, child: &mut Child) -> String {
        if self.workers.is_empty() {
            let Some(pipe) = child.stderr.take() else {
                return "(not captured)".into();
            };
            match drain(pipe, self.stderr.clone()) {
                Ok(worker) => self.workers.push(worker),
                Err(e) => return format!("(unreadable: {e})"),
            }
        }
        self.pipes_done(Instant::now(), Duration::from_secs(1));
        String::from_utf8_lossy(&take(&self.stderr)).into_owned()
    }
}

fn kill_and_reap(child: &mut Child, group: bool) {
    #[cfg(unix)]
    if group {
        if let Ok(pid) = libc::pid_t::try_from(child.id()) {
            // SAFETY: kill takes no pointers; a negative pid signals the process group the child leads.
            unsafe { libc::kill(-pid, libc::SIGKILL) };
        }
    }
    #[cfg(not(unix))]
    let _ = group;
    let _ = child.kill();
    let _ = child.wait();
}

fn drain(mut pipe: impl Read + Send + 'static, buffer: Buffer) -> io::Result<Worker> {
    thread::Builder::new().spawn(move || {
        let mut chunk = [0; 8192];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) => return Ok(()),
                Ok(n) => buffer.lock().unwrap().extend_from_slice(&chunk[..n]),
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
    })
}

fn take(buffer: &Buffer) -> Vec<u8> {
    std::mem::take(&mut *buffer.lock().unwrap_or_else(|e| e.into_inner()))
}

fn log_tail(state: Option<&Path>) -> String {
    let Some(state) = state else {
        return "server.log tail:\n(no state folder)".into();
    };
    let path = state.join("server.log");
    let tail = match std::fs::read_to_string(&path) {
        Ok(text) => {
            let mut lines: Vec<_> = text.lines().rev().take(40).collect();
            lines.reverse();
            lines.join("\n")
        }
        Err(e) => format!("(unreadable: {e})"),
    };
    format!("server.log tail ({}):\n{tail}", path.display())
}
