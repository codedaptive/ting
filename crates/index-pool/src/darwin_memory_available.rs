/// Page size `vm_stat` is assumed to report in when its header gives none (Apple silicon's page size).
const DEFAULT_PAGE_SIZE: u64 = 16384;
/// The page counts Activity Monitor calls available: free plus the reclaimable kinds.
const AVAILABLE_LABELS: [&str; 4] = ["Pages free", "Pages inactive", "Pages speculative", "Pages purgeable"];

/// Available memory in bytes from `/usr/bin/vm_stat` output: free, inactive, speculative and purgeable pages times
/// the reported page size. macOS keeps RAM full of reclaimable cache, so free pages alone read far too low. A label
/// counts only at the start of a line; a missing one counts 0. `None` when the sum is 0.
pub(crate) fn darwin_memory_available(vm_stat: &str) -> Option<u64> {
    let page_size = vm_stat
        .match_indices("page size of ")
        .find_map(|(at, marker)| {
            let rest = &vm_stat[at + marker.len()..];
            let digits = leading_digits(rest);
            Some(digits).filter(|digits| rest[digits.len()..].starts_with(" bytes"))?.parse().ok()
        })
        .unwrap_or(DEFAULT_PAGE_SIZE);
    let pages = AVAILABLE_LABELS.iter().fold(0u64, |sum, label| sum.saturating_add(count(vm_stat, label)));
    Some(pages.saturating_mul(page_size)).filter(|bytes| *bytes > 0)
}

/// The count after `label:` and at least one whitespace character, for the first line that starts so; 0 when none.
fn count(vm_stat: &str, label: &str) -> u64 {
    std::iter::once(0)
        .chain(vm_stat.match_indices('\n').map(|(at, _)| at + 1))
        .find_map(|start| {
            let after_colon = vm_stat[start..].strip_prefix(label)?.strip_prefix(':')?;
            let value = after_colon.trim_start();
            if value.len() == after_colon.len() {
                return None;
            }
            leading_digits(value).parse().ok()
        })
        .unwrap_or(0)
}

/// The ASCII digits `text` starts with (empty when it starts with none).
fn leading_digits(text: &str) -> &str {
    &text[..text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len())]
}
