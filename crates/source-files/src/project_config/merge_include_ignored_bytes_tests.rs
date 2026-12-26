// codechi:test zut
use std::io::ErrorKind::{InvalidData, InvalidInput, Other};
use std::path::Path;

use ::shared::FileSourceError::{Io, NotADirectory, NotAFile, NotALink, NotFound};

use super::merge_include_ignored_bytes::merge_include_ignored_bytes;

#[test]
fn merge_include_ignored_bytes_handles_read_results() {
    let cases: Vec<(&str, _, Result<(&[u8], usize), (_, &str)>)> = vec![
        (
            "absent",
            Err(NotFound),
            Ok((b"{\n  \"includeIgnored\": [\n    \"b/\"\n  ]\n}\n", 1)),
        ),
        (
            "existing",
            Ok(Some(br#"{"includeIgnored":["a/"]}"#.to_vec())),
            Ok((b"{\n  \"includeIgnored\": [\n    \"a/\",\n    \"b/\"\n  ]\n}\n", 1)),
        ),
        (
            "array root",
            Ok(Some(b"[1, 2]".to_vec())),
            Err((InvalidData, "ccting.json is not a JSON object — fix it by hand, then re-run.")),
        ),
        (
            "empty array root",
            Ok(Some(b"[]".to_vec())),
            Err((InvalidData, "ccting.json is not a JSON object — fix it by hand, then re-run.")),
        ),
        (
            "string root",
            Ok(Some(br#""text""#.to_vec())),
            Err((InvalidData, "ccting.json is not a JSON object — fix it by hand, then re-run.")),
        ),
        (
            "number root",
            Ok(Some(b"42".to_vec())),
            Err((InvalidData, "ccting.json is not a JSON object — fix it by hand, then re-run.")),
        ),
        (
            "null root",
            Ok(Some(b"null".to_vec())),
            Err((InvalidData, "ccting.json is not a JSON object — fix it by hand, then re-run.")),
        ),
        (
            "string includeIgnored",
            Ok(Some(br#"{"includeIgnored":"oops"}"#.to_vec())),
            Err((InvalidData, "ccting.json includeIgnored is not an array — fix it by hand, then re-run.")),
        ),
        (
            "number includeIgnored",
            Ok(Some(br#"{"includeIgnored":42}"#.to_vec())),
            Err((InvalidData, "ccting.json includeIgnored is not an array — fix it by hand, then re-run.")),
        ),
        (
            "object includeIgnored",
            Ok(Some(br#"{"includeIgnored":{}}"#.to_vec())),
            Err((InvalidData, "ccting.json includeIgnored is not an array — fix it by hand, then re-run.")),
        ),
        (
            "null includeIgnored",
            Ok(Some(br#"{"includeIgnored":null}"#.to_vec())),
            Err((InvalidData, "ccting.json includeIgnored is not an array — fix it by hand, then re-run.")),
        ),
        (
            "bool includeIgnored",
            Ok(Some(br#"{"includeIgnored":true}"#.to_vec())),
            Err((InvalidData, "ccting.json includeIgnored is not an array — fix it by hand, then re-run.")),
        ),
        (
            "non-strings preserved with addition",
            Ok(Some(br#"{"includeIgnored":["a/",42,null,"c/"]}"#.to_vec())),
            Ok((b"{\n  \"includeIgnored\": [\n    \"a/\",\n    42,\n    null,\n    \"c/\",\n    \"b/\"\n  ]\n}\n", 1)),
        ),
        (
            "non-strings preserved with duplicate",
            Ok(Some(br#"{"includeIgnored":["a/",42,null,"b/"]}"#.to_vec())),
            Ok((b"{\n  \"includeIgnored\": [\n    \"a/\",\n    42,\n    null,\n    \"b/\"\n  ]\n}\n", 0)),
        ),
        (
            "not read whole",
            Ok(None),
            Err((InvalidInput, "cannot read /r/ccting.json: not read whole")),
        ),
        (
            "not a file",
            Err(NotAFile),
            Err((InvalidInput, "cannot read /r/ccting.json: not a regular file")),
        ),
        (
            "not a directory",
            Err(NotADirectory),
            Err((InvalidInput, "cannot read /r/ccting.json: a parent is not a directory")),
        ),
        (
            "not a link",
            Err(NotALink),
            Err((InvalidInput, "cannot read /r/ccting.json: not a link")),
        ),
        (
            "io error",
            Err(Io("permission denied (os error 13)".into())),
            Err((Other, "cannot read /r/ccting.json: permission denied (os error 13)")),
        ),
        (
            "malformed",
            Ok(Some(b"{bad".to_vec())),
            Err((InvalidData, "ccting.json is not valid JSON — fix it by hand, then re-run.")),
        ),
    ];
    for (name, read, expected) in cases {
        let result = merge_include_ignored_bytes(read, Path::new("/r/ccting.json"), &["b/".into()]);
        match expected {
            Ok((bytes, count)) => {
                let (actual, added) = result.unwrap_or_else(|err| panic!("{name}: {err}"));
                assert_eq!(actual, bytes, "{name}");
                assert_eq!(added, count, "{name}");
            }
            Err((kind, message)) => {
                let err = result.expect_err(name);
                assert_eq!(err.kind(), kind, "{name}");
                assert_eq!(err.to_string(), message, "{name}");
            }
        }
    }
}
