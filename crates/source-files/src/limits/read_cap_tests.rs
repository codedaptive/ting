// codechi:test zut
use super::{read_cap, MAX_SOURCE_FILE_SIZE_BYTES};

#[test]
fn read_cap_allows_one_extra_byte_without_overflow() {
    for (limit, expected) in [
        (0, 1),
        (6, 7),
        (MAX_SOURCE_FILE_SIZE_BYTES, 1_048_577),
        (u64::MAX, u64::MAX),
    ] {
        assert_eq!(read_cap(limit), expected, "limit {limit}");
    }
}
