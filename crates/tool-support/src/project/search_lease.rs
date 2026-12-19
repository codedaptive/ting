use super::IndexedProject;
use ::search::search::corpus::SearchReader;

pub struct SearchLease<'a> {
    pub(super) project: &'a IndexedProject,
    pub(super) reader: Option<SearchReader>,
}
