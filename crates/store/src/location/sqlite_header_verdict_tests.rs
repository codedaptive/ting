// codechi:test zut
use super::header_verdict::HeaderVerdict;
use super::sqlite_header_verdict::sqlite_header_verdict;

fn header(fields: [u8; 8]) -> Vec<u8> {
    let mut head = b"SQLite format 3\0".to_vec();
    head.extend(fields);
    head.resize(100, 0);
    head
}

#[test]
fn sqlite_header_verdict_cases() {
    for (name, head, expected) in [
        ("empty", vec![], HeaderVerdict::NoSqliteHeader),
        ("plain text", b"not a SQLite database".to_vec(), HeaderVerdict::NoSqliteHeader),
        ("magic alone", b"SQLite format 3\0".to_vec(), HeaderVerdict::InvalidSqlite),
        ("magic and zeros", header([0, 0, 0, 0, 0, 0, 0, 0]), HeaderVerdict::InvalidSqlite),
        ("page 4096", header([0x10, 0, 1, 1, 0, 64, 32, 32]), HeaderVerdict::ValidSqlite),
        ("page 65536", header([0, 1, 1, 1, 0, 64, 32, 32]), HeaderVerdict::ValidSqlite),
        ("page 256", header([1, 0, 1, 1, 0, 64, 32, 32]), HeaderVerdict::InvalidSqlite),
        ("page 768", header([3, 0, 1, 1, 0, 64, 32, 32]), HeaderVerdict::InvalidSqlite),
        ("version 3", header([0x10, 0, 1, 3, 0, 64, 32, 32]), HeaderVerdict::InvalidSqlite),
        ("usable 472", header([2, 0, 1, 1, 40, 64, 32, 32]), HeaderVerdict::InvalidSqlite),
        ("payload fraction 65", header([0x10, 0, 1, 1, 0, 65, 32, 32]), HeaderVerdict::InvalidSqlite),
    ] {
        assert_eq!(sqlite_header_verdict(&head), expected, "{name}");
    }
}
