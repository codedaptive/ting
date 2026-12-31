// codechi:test zut
use super::test_support::{named, refs, run, CICS};
use ::shared::{EdgeKind, NodeKind};

/// Fork answer for `CICS`: a double-quoted program literal, a lower-case TRANSID upper-cased, a five-character
/// TRANSID dropped, and a multi-line SQL include as an import signed on one line.
#[test]
fn zut_cics_and_sql_shapes() {
    let result = run("t.cbl", CICS);
    assert_eq!(
        refs(&result, EdgeKind::Calls),
        [("cics-transid:NX01", 11, 11, "P1"), ("PRG#1", 12, 11, "P1"), ("cics-transid:AB", 13, 11, "P1")]
    );
    assert_eq!(refs(&result, EdgeKind::Imports), [("MEMB1", 15, 11, "P1")]);
    let import = named(&result, "MEMB1");
    assert_eq!((import.kind, import.start_line, import.end_line), (NodeKind::Import, 15, 17));
    assert_eq!(import.signature.as_deref(), Some("EXEC SQL INCLUDE MEMB1 END-EXEC"));
    assert_eq!(import.qualified_name, "T::MEMB1");
}
