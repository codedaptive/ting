use super::{DaemonRetry, ProxyLink};
use crate::local_ipc::LocalStream;
use std::io::BufRead;

pub fn run_proxy(
    link: ProxyLink,
    connect: impl Fn() -> Result<LocalStream, String> + Send + 'static,
    retry: Option<DaemonRetry>,
    input: impl BufRead,
) -> std::io::Result<()> {
    ccsrv_relay::run_proxy(link.0, connect, retry, input)
}
