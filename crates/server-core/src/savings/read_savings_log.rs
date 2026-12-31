use super::append_savings_line::LOG_NAMES;
use std::fs;
use std::path::Path;

pub fn read_savings_log(state_dir: &Path) -> String {
    let mut log = String::new();
    for name in LOG_NAMES {
        let Ok(bytes) = fs::read(state_dir.join(name)) else { continue };
        for line in bytes.split_inclusive(|b| *b == b'\n').filter_map(|line| std::str::from_utf8(line).ok()) {
            if !log.is_empty() && !log.ends_with('\n') {
                log.push('\n');
            }
            log.push_str(line);
        }
    }
    log
}
