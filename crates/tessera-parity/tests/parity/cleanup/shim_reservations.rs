//! Sorted numeric suffixes of `invocation-<n>` entries under `root/shim`, without checking their file type.
//! Reading disk rather than the trace counts reservations even if startup died before logging; unreadable dirs give none.
use std::fs;
use std::path::Path;

pub fn shim_reservations(root: &Path) -> Vec<u32> {
    let Ok(entries) = fs::read_dir(root.join("shim")) else {
        return Vec::new();
    };
    let mut slots: Vec<u32> = entries
        .filter_map(|entry| {
            let name = entry.ok()?.file_name();
            name.to_str()?
                .strip_prefix("invocation-")?
                .parse::<u32>()
                .ok()
        })
        .collect();
    slots.sort_unstable();
    slots
}
