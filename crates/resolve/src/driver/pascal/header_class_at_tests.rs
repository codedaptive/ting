// codechi:test rit
use super::pascal_fixture::project;
use super::pascal_headers_tests::HEADED_UNIT;
use super::{header_class_at, PascalMemo};

#[test]
fn zut_header_class_at() {
    let ctx = project(&[("u.pas", HEADED_UNIT)], vec![]);
    let memo = PascalMemo::default();
    let rows = [
        (2, None),
        (5, Some("TFoo")),
        (6, Some("TFoo")),
        (7, None),
        (8, Some("TList::TEnum")),
        (9, None),
        (100, None),
    ];
    for (line, expected) in rows {
        assert_eq!(header_class_at("u.pas", line, &ctx, &memo).as_deref(), expected, "line {line}");
    }
}
