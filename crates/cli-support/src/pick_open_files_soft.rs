pub fn pick_open_files_soft(soft: u64, hard: u64, os_cap: Option<u64>) -> Option<u64> {
    let target = hard.min(os_cap.unwrap_or(hard));
    (target > soft).then_some(target)
}
