use std::io;
#[cfg(unix)]
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
#[cfg(unix)]
use std::sync::{Mutex, MutexGuard};

/// The signals a builder stops on.
#[cfg(unix)]
const SIGNALS: [libc::c_int; 2] = [libc::SIGTERM, libc::SIGINT];

#[cfg(unix)]
static GENERATION: AtomicUsize = AtomicUsize::new(0);
#[cfg(unix)]
static INSTALLED: Mutex<Installed> = Mutex::new(Installed { guards: 0, previous: [libc::SIG_DFL; 2] });

/// The live guards, and the dispositions the first guard's install replaced (by `SIGNALS` index), which the
/// last guard's drop puts back: a builder started in the background may have inherited SIGINT ignored.
#[cfg(unix)]
struct Installed {
    guards: usize,
    previous: [libc::sighandler_t; 2],
}

#[cfg(unix)]
extern "C" fn on_signal(_: libc::c_int) {
    GENERATION.fetch_add(1, Ordering::SeqCst);
}

#[cfg(unix)]
fn installed() -> MutexGuard<'static, Installed> {
    INSTALLED.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(unix)]
/// Puts back `previous[i]` for `SIGNALS[i]`, for as many as `previous` holds.
fn restore(previous: &[libc::sighandler_t]) {
    for (signal, disposition) in SIGNALS.into_iter().zip(previous) {
        // SAFETY: `disposition` is what `signal` returned for this same signal, a valid disposition for it.
        unsafe { libc::signal(signal, *disposition) };
    }
}

#[cfg(unix)]
/// Installs `on_signal` for every signal, saving what each replaced; a `SIG_ERR` puts back the ones already set.
fn install(previous: &mut [libc::sighandler_t; 2]) -> io::Result<()> {
    let handler = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
    for (index, signal) in SIGNALS.into_iter().enumerate() {
        // SAFETY: on_signal only increments a static atomic, which is async-signal-safe.
        let replaced = unsafe { libc::signal(signal, handler) };
        if replaced == libc::SIG_ERR {
            let error = io::Error::last_os_error();
            restore(&previous[..index]);
            return Err(error);
        }
        previous[index] = replaced;
    }
    Ok(())
}

#[cfg(unix)]
struct Handlers;

#[cfg(unix)]
impl Drop for Handlers {
    fn drop(&mut self) {
        let mut installed = installed();
        installed.guards -= 1;
        if installed.guards == 0 {
            restore(&installed.previous);
        }
    }
}

/// The first guard installs the process's handlers; the last drop restores the dispositions that install
/// replaced. Each source observes every signal received during its own guard's lifetime without clearing another
/// run's signal. Keep the guard until the run returns, not merely until its watcher ends, so a second signal
/// during teardown remains harmless. An install that `signal` refuses (`SIG_ERR`) is an `Err`, with no guard
/// taken and every disposition as it was.
#[cfg(unix)]
pub(crate) fn install_stop_signals() -> (io::Result<impl Drop>, Arc<dyn Fn() -> bool + Send + Sync>) {
    let mut installed = installed();
    let generation = GENERATION.load(Ordering::SeqCst);
    let source = Arc::new(move || GENERATION.load(Ordering::SeqCst) != generation);
    if installed.guards == 0 {
        if let Err(error) = install(&mut installed.previous) {
            return (Err(error), source);
        }
    }
    installed.guards += 1;
    (Ok(Handlers), source)
}

/// The guard off unix: nothing was installed, so dropping it restores nothing.
#[cfg(not(unix))]
struct NoHandlers;

#[cfg(not(unix))]
impl Drop for NoHandlers {
    fn drop(&mut self) {}
}

/// Off unix, installs no handlers: the guard is `NoHandlers` and the source never fires. The builder stops when
/// its stdin closes (`BuilderClient::stop` closes it), and since the source reads false on that close,
/// `run_builder` gives the service its `exit_grace`.
#[cfg(not(unix))]
pub(crate) fn install_stop_signals() -> (io::Result<impl Drop>, Arc<dyn Fn() -> bool + Send + Sync>) {
    (Ok(NoHandlers), Arc::new(|| false))
}
