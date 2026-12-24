#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexAnswer {
    Indexed,
    OutsideRoot,
    Missing,
    NotAFile,
    Excluded,
    Ignored,
    NotSource,
}
