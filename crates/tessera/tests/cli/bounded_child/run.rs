// codechi:test rit
use super::drain::drain;
use super::exited_unreaped::exited_unreaped;
use super::kill_and_reap::kill_and_reap;
use super::take::take;
use super::{Buffer, Worker};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Output};
use std::thread;
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_millis(20);

pub(super) struct Run {
    started: Instant,
    group: bool,
    folder: PathBuf,
    stdout: Buffer,
    stderr: Buffer,
    workers: Vec<Worker>,
}

impl Run {
    pub(super) fn new(folder: Option<&Path>, group: bool) -> Self {
        Self {
            started: Instant::now(),
            group,
            folder: folder
                .map(Path::to_owned)
                .unwrap_or_else(|| std::env::current_dir().unwrap_or_default()),
            stdout: Buffer::default(),
            stderr: Buffer::default(),
            workers: Vec::new(),
        }
    }

    fn capture(&mut self, child: &mut Child, input: Option<&[u8]>) -> io::Result<()> {
        if let Some(stderr) = child.stderr.take() {
            self.workers.push(drain(stderr, self.stderr.clone())?);
        }
        if !self.group {
            return Ok(());
        }
        self.workers
            .push(drain(child.stdout.take().unwrap(), self.stdout.clone())?);
        if let (Some(bytes), Some(mut stdin)) = (input, child.stdin.take()) {
            let bytes = bytes.to_vec();
            self.workers.push(thread::Builder::new().spawn(move || {
                match stdin.write_all(&bytes) {
                    Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
                    result => result,
                }
            })?);
        }
        Ok(())
    }

    pub(super) fn wait(
        mut self,
        child: &mut Child,
        line: &str,
        input: Option<&[u8]>,
        limit: Duration,
        on_timeout: &mut dyn FnMut() -> String,
    ) -> Result<Output, String> {
        if let Err(error) = self.capture(child, input) {
            kill_and_reap(child, self.group);
            return Err(format!("capture `{line}`: {error}"));
        }
        let exited = loop {
            match exited_unreaped(child) {
                Ok(false) if self.started.elapsed() < limit => thread::sleep(POLL),
                Ok(exited) => break exited,
                Err(error) => {
                    let message = format!("wait `{line}`: {error}");
                    #[cfg(unix)]
                    if error.raw_os_error() == Some(libc::ECHILD) {
                        return Err(message);
                    }
                    kill_and_reap(child, self.group);
                    return Err(message);
                }
            }
        };
        if exited && self.pipes_done(self.started, limit) {
            let status = child.wait().map_err(|e| format!("wait `{line}`: {e}"))?;
            for worker in self.workers {
                worker
                    .join()
                    .map_err(|_| format!("pipe worker panicked: `{line}`"))?
                    .map_err(|e| format!("pipe for `{line}`: {e}"))?;
            }
            return Ok(Output {
                status,
                stdout: take(&self.stdout),
                stderr: take(&self.stderr),
            });
        }
        let elapsed = self.started.elapsed();
        kill_and_reap(child, self.group);
        let hook = on_timeout();
        let stderr = self.stderr_so_far();
        let pipes = if exited {
            "; pipes still open after exit"
        } else {
            ""
        };
        Err(format!(
            "bounded_output: `{line}` in {} did not finish within {limit:?}; killed after \
             {elapsed:?} elapsed (pid {}){pipes}\nstderr so far:\n{stderr}\n{hook}",
            self.folder.display(),
            child.id()
        ))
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

    fn stderr_so_far(&self) -> String {
        if self.workers.is_empty() {
            return "(not captured)".into();
        }
        self.pipes_done(Instant::now(), Duration::from_secs(1));
        String::from_utf8_lossy(&take(&self.stderr)).into_owned()
    }
}
