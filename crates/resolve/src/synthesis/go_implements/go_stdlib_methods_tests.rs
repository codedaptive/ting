// codechi:test zut
//! Fork 4fdda779 go-stdlib-methods.ts:24-254 (`GO_STDLIB_METHODS`, `GO_ERROR_METHODS`, `goStdlibMethods`).

use super::go_stdlib_methods;

#[test]
fn zut_go_stdlib_methods() {
    let rows: &[(Option<&str>, &str, Option<&[(&str, &str)]>)] = &[
        (Some("io"), "Reader", Some(&[("Read", "1/2")])),
        (Some("io"), "ReadWriteCloser", Some(&[("Close", "0/1"), ("Read", "1/2"), ("Write", "1/2")])),
        (Some("compress/gzip"), "Writer", Some(&[("Close", "0/1"), ("Flush", "0/1"), ("Reset", "1/0"), ("Write", "1/2")])),
        (Some("net/http"), "ResponseWriter", Some(&[("Header", "0/1"), ("Write", "1/2"), ("WriteHeader", "1/0")])),
        (Some("context"), "Context", Some(&[("Deadline", "0/2"), ("Done", "0/1"), ("Err", "0/1"), ("Value", "1/1")])),
        (Some("hash"), "Hash32", Some(&[("BlockSize", "0/1"), ("Reset", "0/0"), ("Size", "0/1"), ("Sum", "1/1"), ("Sum32", "0/1"), ("Write", "1/2")])),
        (Some("image/color"), "Color", Some(&[("RGBA", "0/4")])),
        (None, "error", Some(&[("Error", "0/1")])),
        (None, "Reader", None),
        (Some("io"), "error", None),
        (Some("io"), "Nope", None),
        (Some("nope"), "Reader", None),
        (Some(""), "Reader", None),
    ];
    for (import_path, type_name, want) in rows {
        assert_eq!(go_stdlib_methods(*import_path, type_name), *want, "{import_path:?} {type_name}");
    }
    // Rows wrapped across source lines still read as one space-separated list: (type, count, first, last).
    let long_rows = [
        (Some("os"), "File", 25, ("Chdir", "0/1"), ("WriteTo", "1/2")),
        (Some("testing"), "TB", 24, ("ArtifactDir", "0/1"), ("private", "0/0")),
        (Some("reflect"), "Type", 41, ("Align", "0/1"), ("uncommon", "0/1")),
        (Some("net"), "UDPConn", 22, ("Close", "0/1"), ("WriteToUDPAddrPort", "2/2")),
    ];
    for (import_path, type_name, count, first, last) in long_rows {
        let methods = go_stdlib_methods(import_path, type_name).unwrap_or_default();
        assert_eq!((methods.len(), methods.first(), methods.last()), (count, Some(&first), Some(&last)), "{type_name}");
    }
}
