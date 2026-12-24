use super::OverCeiling;

impl OverCeiling {
    pub fn message(&self) -> String {
        format!("{} has {} lineage levels", self.root, self.levels)
    }
}
