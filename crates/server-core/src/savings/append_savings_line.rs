use std::path::Path;

pub(super) const LOG_NAMES: [&str; 2] = ["savings.jsonl.1", "savings.jsonl"];
const SAVINGS_LOG_BOUND: u64 = 16 * 1024 * 1024;

pub fn append_savings_line(state_dir: &Path, line: &str) {
    let _ = host_lock::log_file::append_bounded(state_dir, LOG_NAMES, line, SAVINGS_LOG_BOUND);
}
