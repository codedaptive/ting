use std::time::Duration;

pub(super) trait HeldPortClock {
    fn remaining(&self) -> Duration;
    fn wait(&self, pause: Duration);
}
