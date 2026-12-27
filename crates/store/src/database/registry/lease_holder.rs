#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LeaseHolder {
    pub pid: u32,
    pub started_at: i64,
}
