use super::held_port_clock::HeldPortClock;
use super::ReachFailure;
use crate::http::HttpProbe;
use std::time::Duration;

pub(super) fn retry_held_port<T>(
    port: u16,
    pause: Duration,
    probe: &dyn Fn(u16) -> HttpProbe,
    clock: &dyn HeldPortClock,
    attempt: &mut dyn FnMut() -> Result<Option<T>, ReachFailure>,
) -> Result<T, ReachFailure> {
    if !matches!(probe(port), HttpProbe::Serves { .. }) {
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
