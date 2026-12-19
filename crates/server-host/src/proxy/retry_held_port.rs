use super::held_port_clock::HeldPortClock;
use super::{HeldPort, ReachFailure};
use crate::http::HttpProbe;
use std::time::Duration;

pub(super) fn retry_held_port<T>(
    port: u16,
    held: HeldPort,
    pause: Duration,
    probe: &dyn Fn(u16) -> HttpProbe,
    clock: &dyn HeldPortClock,
    attempt: &mut dyn FnMut() -> Result<Option<T>, ReachFailure>,
) -> Result<T, ReachFailure> {
    while !matches!(probe(port), HttpProbe::Serves { .. }) {
        if held == HeldPort::Report || clock.remaining() <= pause {
            return Err(ReachFailure::PortHeldByOther { port });
        }
        clock.wait(pause);
    }
    if held == HeldPort::Report {
        return Err(ReachFailure::PortHeld { port });
    }
    loop {
        if let Some(found) = attempt()? {
            return Ok(found);
        }
        if clock.remaining() <= pause {
            return Err(ReachFailure::PortHeld { port });
        }
        clock.wait(pause);
    }
}
