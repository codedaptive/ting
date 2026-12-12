use super::{LinkStatus, PingCheck, PingClock, ProxyLink};
use std::time::Instant;

pub(super) fn ping_server_while_waiting(link: &ProxyLink, generation: u64) {
    let mut state = link.state.lock().unwrap_or_else(|e| e.into_inner());
    let mut idle = true;
    while let LinkStatus::Ready(_, writer) = &state.status {
        let mut ping = link.ping.lock().unwrap_or_else(|e| e.into_inner());
        let (current, clock) = &mut *ping;
        if *current != generation {
            return;
        }
        if state.inflight.is_empty() {
            drop(ping);
            idle = true;
            state = link.changed.wait(state).unwrap_or_else(|e| e.into_inner());
            continue;
        }
        let now = Instant::now();
        if idle {
            *clock = PingClock::new(clock.every, now);
            idle = false;
        }
        let check = clock.check(now);
        drop(ping);
        match check {
            PingCheck::Wait(duration) => {
                state = link
                    .changed
                    .wait_timeout(state, duration)
                    .unwrap_or_else(|e| e.into_inner())
                    .0;
            }
            PingCheck::Send(line) => {
                let _ = writer.send(line);
            }
            PingCheck::Silent(reason) => {
                link.fail_locked(state, &reason);
                return;
            }
        }
    }
}
