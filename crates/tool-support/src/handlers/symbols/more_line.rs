use super::limit_hint;

pub(crate) fn more_line(shown: usize, total: usize) -> String {
    format!("- … +{} more; {}", total - shown, limit_hint(total))
}
