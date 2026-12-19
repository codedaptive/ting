use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FrameworkMemo {
    pub(crate) files_key: u64,
    pub(crate) names: Vec<String>,
    pub(crate) markers: Vec<(String, Option<(SystemTime, u64)>)>,
}
