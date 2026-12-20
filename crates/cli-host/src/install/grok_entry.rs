#[derive(PartialEq)]
pub(super) enum GrokEntry {
    Gone,
    Ours,
    Foreign,
    Unknown,
}
