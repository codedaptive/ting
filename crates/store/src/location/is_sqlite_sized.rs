const SQLITE_HEADER_SIZE: u64 = 100;
pub(super) fn is_sqlite_sized(is_file: bool, len: u64) -> bool {
    is_file && len >= SQLITE_HEADER_SIZE
}
