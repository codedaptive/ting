#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimedBase {
    pub pin: u64,
    pub chain: String,
    pub commit: String,
    pub job_under_way: bool,
}
