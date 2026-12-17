// codechi:test rit
use super::pascal_fixture::project;
use super::{pascal_includer_of, PascalMemo};

#[test]
fn zut_pascal_includer_of() {
    let ctx = project(
        &[
            ("lib/x.pas", "{$I mormot.core.os.posix.inc}"),
            ("src/mormot.core.os.pas", "{$I mormot.core.os.posix.inc}"),
            ("src/mormot.core.os.posix.inc", ""),
            ("src/orphan.inc", ""),
            ("src/other.pas", "{$I mormot.core.os.posix.inc}"),
        ],
        vec![],
    );
    let memo = PascalMemo::default();
    let rows = [("src/mormot.core.os.posix.inc", Some("src/mormot.core.os.pas")), ("src/orphan.inc", None)];
    for (inc, expected) in rows {
        assert_eq!(pascal_includer_of(inc, &ctx, &memo).as_deref(), expected, "{inc}");
    }
}
