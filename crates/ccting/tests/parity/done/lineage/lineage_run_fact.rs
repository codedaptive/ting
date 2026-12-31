use super::LineageRun;

impl LineageRun {
    pub fn fact(&self, key: &str) -> &str {
        self.facts.iter().find(|(k, _)| k == key).map_or("", |(_, value)| value.as_str())
    }
}
