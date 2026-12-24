// codechi:test zut
use std::path::Path;

use super::immutable_uri::immutable_uri;

#[cfg(unix)]
const CASES: &[(&str, &str)] = &[
    ("/tmp/a b/ccting.db", "file:///tmp/a%20b/ccting.db?mode=ro&immutable=1"),
    ("/x/50%?#.db", "file:///x/50%25%3F%23.db?mode=ro&immutable=1"),
    ("idx/ccting.db", "file:idx/ccting.db?mode=ro&immutable=1"),
];

#[cfg(windows)]
const CASES: &[(&str, &str)] = &[(r"C:\p\ccting.db", "file:///C:/p/ccting.db?mode=ro&immutable=1")];

#[test]
fn immutable_uri_cases() {
    for (path, expected) in CASES {
        assert_eq!(immutable_uri(Path::new(path)).as_deref(), Some(*expected), "{path}");
    }
}
