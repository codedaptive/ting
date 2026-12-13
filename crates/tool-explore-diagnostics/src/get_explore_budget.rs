//! Guidance is advisory: extra calls are never refused or rate-limited.
pub fn get_explore_budget(file_count: usize) -> usize {
    match file_count {
        0..500 => 1,
        500..5000 => 2,
        5000..15000 => 3,
        15000..25000 => 4,
        _ => 5,
    }
}
