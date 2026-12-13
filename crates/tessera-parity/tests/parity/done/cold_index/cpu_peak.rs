//! A run's CPU and peak memory, or why they were not measured. A type with no behaviour has no sibling test;
//! read_run_records' and render_done_4's tests prove how it is filled and printed.

/// The CPU and peak fields of one `run` line (read_run_records has the schema).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CpuPeak {
    /// fork: /usr/bin/time -l of the init tree (user, sys, ru_maxrss); tessera: client + server + builder with their
    /// reaped children, peak the max lifetime footprint of the three.
    Measured { user_s: String, sys_s: String, peak_bytes: u64 },
    /// The why, without the "not measured: " prefix.
    NotMeasured(String),
}
