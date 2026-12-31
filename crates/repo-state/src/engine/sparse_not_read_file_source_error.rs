use super::SparseNotRead;

impl From<SparseNotRead> for ::shared::FileSourceError {
    fn from(value: SparseNotRead) -> Self {
        Self::Io(value.to_string())
    }
}
