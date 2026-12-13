//! Failure-only evidence, emitted during unwinding while the inspection test's sandbox still exists.
use super::{read_shim_trace, ShimEvidence};

impl Drop for ShimEvidence {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!(
                "ps shim trace (missing stages mark boundaries, not causes; free execs intentionally lack node/ps-end; held ps-end reports real-ps ms):\n{}",
                read_shim_trace(&self.root)
            );
        }
    }
}
