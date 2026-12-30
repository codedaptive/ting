//! `spawn_builder`: start a builder child.

use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::client_shared::ClientShared;
use super::client_state::ClientState;
use super::read_builder::read_builder;
use super::running_builder::RunningBuilder;
use super::schedule_restart::schedule_restart;

/// The fork's `spawn`: runs `<program> <args>` with this process's environment plus `envs`, its stdin and stdout
/// piped (the JSON lines), its stderr this process's own (so the builder's diagnostics land where the server's do).
/// The child becomes the current one, under the next generation, and a reader thread takes its messages and its exit
/// (`read_builder`). A spawn that fails is logged and the next try scheduled (`schedule_restart`). Called with the
/// lock held; does nothing once the client stops.
pub(super) fn spawn_builder(shared: &Arc<ClientShared>, state: &mut ClientState) {
    if state.stopping {
        return;
    }
    let options = &shared.options;
    let spawned = Command::new(&options.program)
        .args(&options.args)
        .envs(options.envs.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(e) => {
            shared.log(&format!("could not start the index builder: {e}"));
            schedule_restart(state, None, Instant::now(), &options.timings);
            return;
        }
    };
    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        // Both are piped above, so std always gives them; a child without them would be unreachable.
        let _ = child.kill();
        schedule_restart(state, None, Instant::now(), &options.timings);
        return;
    };
    state.generation += 1;
    let generation = state.generation;
    let pid = child.id();
    let reader_shared = shared.clone();
    let reader = std::thread::Builder::new()
        .name("ting-builder-client".into())
        .spawn(move || read_builder(reader_shared, child, stdout, generation));
    if let Err(e) = reader {
        shared.log(&format!("could not read the index builder (pid {pid}): {e}"));
        schedule_restart(state, None, Instant::now(), &options.timings);
        return;
    }
    let stdin: Box<dyn Write + Send> = Box::new(stdin);
    state.child = Some(RunningBuilder { pid, generation, stdin: Some(Arc::new(Mutex::new(stdin))), started_at: Instant::now() });
}
