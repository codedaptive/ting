use std::sync::mpsc::Sender;
use std::sync::Arc;

use super::install_stop_signals::install_stop_signals;
use super::process_event::ProcessEvent;
#[cfg(unix)]
use super::server_gone::server_gone;
use super::watch_stop_signal::watch_stop_signal;

pub(super) fn listen_for_stop(
    stop_signal: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    events: Sender<ProcessEvent>,
) -> Result<(impl Drop, Option<impl Drop>, Arc<dyn Fn() -> bool + Send + Sync>), String> {
    #[cfg(unix)]
    let parent = std::os::unix::process::parent_id();
    let (handlers, source) = match stop_signal {
        Some(source) => (None, source),
        None => {
            let (handlers, source) = install_stop_signals();
            let handlers = handlers.map_err(|e| format!("cannot install the builder's stop signal handlers: {e}"))?;
            (Some(handlers), source)
        }
    };
    #[cfg(unix)]
    let source: Arc<dyn Fn() -> bool + Send + Sync> =
        Arc::new(move || source() || server_gone(parent, std::os::unix::process::parent_id()));
    let watch =
        watch_stop_signal(source.clone(), events).map_err(|e| format!("cannot watch for the builder's stop signal: {e}"))?;
    Ok((watch, handlers, source))
}
