//! What one adapter run printed and how it ended.
#[derive(Debug)]
pub struct AdapterRun {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}
