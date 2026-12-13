//! Run the builder on a pair of pipes and hold its state directory until shutdown.

mod install_stop_signals;
mod job_log_file;
mod lock;
mod options;
mod pipes;
mod run_builder;
mod startup;
mod stop;
pub use options::BuilderProcessOptions;
pub use run_builder::run_builder;

#[cfg(feature = "test-support")]
pub mod test_support {
    use crate::pipes::{read_lines, ProcessEvent};
    use std::{io::Read, path::Path, sync::mpsc};

    /// Keep the real state lock alive until the caller drops the guard.
    pub fn state_lock(dir: &Path) -> impl Drop {
        crate::lock::take_state_lock(dir).unwrap()
    }

    /// Collect the reader's lines, with None for each close event.
    pub fn events_of(input: impl Read) -> Vec<Option<String>> {
        let (send, receive) = mpsc::channel();
        read_lines(input, &send);
        drop(send);
        receive
            .into_iter()
            .map(|event| match event {
                ProcessEvent::Line(line) => Some(line),
                ProcessEvent::Closed => None,
                ProcessEvent::Signalled => panic!("the reader sent a signal"),
            })
            .collect()
    }
}
