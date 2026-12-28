use super::LineageRun;

impl LineageRun {
    pub fn known(&self, key: &str) -> Result<&str, String> {
        match self.fact(key) {
            "" => Err(format!("missing {key}")),
            value => Ok(value),
        }
    }
}
