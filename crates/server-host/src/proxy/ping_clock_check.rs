use super::{PingCheck, PingClock};
use std::time::Instant;

impl PingClock {
    pub fn check(&mut self, now: Instant) -> PingCheck {
        if now < self.due {
            return PingCheck::Wait(self.due - now);
        }
        if self.unanswered {
            return PingCheck::Silent(format!(
                "the Ting server stopped answering pings for {:?}", self.every
            ));
        }
        self.sequence += 1;
        self.unanswered = true;
        self.due = now + self.every;
        PingCheck::Send(format!(
            r#"{{"jsonrpc":"2.0","id":"ccting-ping-{}","method":"ping"}}"#, self.sequence
        ))
    }
}
