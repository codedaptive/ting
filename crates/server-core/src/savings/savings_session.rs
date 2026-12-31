use std::path::Path;

pub trait SavingsSession: Send + Sync {
    fn counts(&self) -> bool;
    fn line_on(&self) -> bool;
    fn credit(&self, files: &[(String, String)]) -> Vec<String>;
    fn record(&self, folder: &Path, verb: &str, output_tokens: u64, baseline_tokens: u64);
}
