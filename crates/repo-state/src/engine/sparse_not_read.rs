#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SparseNotRead;

impl std::fmt::Display for SparseNotRead {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("sparse membership not read")
    }
}
