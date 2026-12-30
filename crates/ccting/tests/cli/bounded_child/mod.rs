// codechi:test rit
mod bounded_child_wait;
mod bounded_run;
mod drain;
mod exited_unreaped;
mod kill_and_reap;
mod run;
mod take;

pub(crate) use bounded_child_wait::bounded_child_wait;
pub(crate) use bounded_run::bounded_run;

type Buffer = std::sync::Arc<std::sync::Mutex<Vec<u8>>>;
type Worker = std::thread::JoinHandle<std::io::Result<()>>;
