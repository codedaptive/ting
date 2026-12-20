use super::new_index_result::new_index_result;
use super::IndexResult;

pub(super) fn empty_result() -> IndexResult {
    new_index_result(0, 0.0)
}
