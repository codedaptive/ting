#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnGeneration {
    pub folder: String,
    pub index_folder: String,
    pub generation: u64,
}
