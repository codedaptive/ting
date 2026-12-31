// codechi:test rit
use super::pascal_fixture::project;
use super::pascal_headers_tests::HEADED_UNIT;
use super::{routine_header_at, PascalMemo};

#[test]
fn zut_routine_header_at() {
    let ctx = project(&[("u.pas", HEADED_UNIT)], vec![]);
    let memo = PascalMemo::default();
    let rows = [(2, 2), (3, 3), (6, 5), (7, 5), (9, 9), (12, 9)];
    for (line, expected) in rows {
        assert_eq!(routine_header_at("u.pas", line, &ctx, &memo), expected, "line {line}");
    }
}
