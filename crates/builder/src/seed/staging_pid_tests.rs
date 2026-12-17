// codechi:test rit
use super::staging_pid;
use store::location::DATABASE_FILENAME;

#[test]
fn staging_pid_accepts_only_the_contract_names() {
    let staged = |rest: &str| format!("{DATABASE_FILENAME}.seed-{rest}");
    let cases = [
        (staged("123-a09f.tmp"), Some(123)),
        (staged("123-a09f.tmp-journal"), Some(123)),
        (staged("123-a09f.tmp-wal"), Some(123)),
        (staged("123-a09f.tmp-shm"), Some(123)),
        (staged("123-A09F.tmp"), None),
        (staged("123-.tmp"), None),
        ("codegraph.db.seed-123-a09f.tmp".to_string(), None),
        (staged("123-a09f.tmp-wal2"), None),
        (staged("4294967296-a.tmp"), None),
        (format!("prefix-{}", staged("123-a.tmp")), None),
        (staged("-a.tmp"), None),
        (staged("0-0.tmp"), Some(0)),
        (staged("123-a09f.tmp-search.db"), Some(123)),
        (staged("123-a09f.tmp-search-delta.db"), Some(123)),
        (staged("123-a09f.tmp-search-base-7.db"), Some(123)),
        (staged("123-a09f.tmp-search.db-wal"), None),
        (staged("123-a09f.tmp-searchdb"), None),
        (staged("123-a09f.tmp-delta.db"), None),
    ];
    for (name, expected) in cases {
        assert_eq!(staging_pid(&name), expected, "{name}");
    }
}
