use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use super::sample_peak::sample_peak;
use super::BuilderMachine;

struct Readings {
    next: AtomicUsize,
    fell: mpsc::Sender<()>,
}

impl BuilderMachine for Readings {
    fn cores(&self) -> usize {
        unreachable!()
    }

    fn available_memory(&self) -> u64 {
        unreachable!()
    }

    fn resident_memory(&self) -> u64 {
        match self.next.fetch_add(1, Ordering::SeqCst) {
            0 => 10,
            1 => 90,
            2 => {
                self.fell.send(()).unwrap();
                20
            }
            _ => 20,
        }
    }
}

#[test]
fn retains_the_highest_sample_when_resident_memory_falls() {
    let (fell, observed) = mpsc::channel();
    let machine = Readings { next: 0.into(), fell };
    let result = sample_peak(&machine, Duration::ZERO, || {
        observed.recv().unwrap();
        42
    });
    assert_eq!(result, (42, 90));
}
