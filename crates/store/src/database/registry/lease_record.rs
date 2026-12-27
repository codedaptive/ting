use super::{LeaseHolder, LeasedStore};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaseRecord {
    pub view_id: i64,
    pub holder: LeaseHolder,
    pub store: LeasedStore,
}
