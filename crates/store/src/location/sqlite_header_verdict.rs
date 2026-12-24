use super::header_verdict::HeaderVerdict;

const HEADER_LEN: usize = 100;

pub(super) fn sqlite_header_verdict(head: &[u8]) -> HeaderVerdict {
    if !head.starts_with(b"SQLite format 3\0") {
        return HeaderVerdict::NoSqliteHeader;
    }
    let mut page = [0u8; HEADER_LEN];
    let len = head.len().min(HEADER_LEN);
    page[..len].copy_from_slice(&head[..len]);
    let page_size = (u32::from(page[16]) << 8) | (u32::from(page[17]) << 16);
    if page[19] <= 2
        && page_size.is_power_of_two()
        && (512..=65536).contains(&page_size)
        && page_size - u32::from(page[20]) >= 480
        && page[21..24] == [64, 32, 32]
    {
        HeaderVerdict::ValidSqlite
    } else {
        HeaderVerdict::InvalidSqlite
    }
}
