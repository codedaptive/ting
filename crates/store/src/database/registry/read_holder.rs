use super::LeaseHolder;
use crate::row::read::integer;
use crate::row::{KitRow, RowError};

pub(super) fn read_holder(row: &KitRow) -> Result<LeaseHolder, RowError> {
    Ok(LeaseHolder { pid: integer(row, "pid")?, started_at: integer(row, "started_at")? })
}
