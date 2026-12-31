use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MarkerStamp {
    Stat(Option<(SystemTime, u64)>),
    Revision(Option<String>),
}
