use std::time::{Duration, Instant};

pub(super) fn await_layer_caught_up(finished: impl Fn() -> bool, bound: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < bound {
        if finished() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(15).min(bound.saturating_sub(start.elapsed())));
    }
    finished()
}
