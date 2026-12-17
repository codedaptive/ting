// codechi:test zut
use super::test_support::{named, refs, run, WRITES};
use ::shared::{EdgeKind, NodeKind};

/// Fork answer for `WRITES`: a quoted book with a library is the unquoted book, signed with the statement.
#[test]
fn zut_a_quoted_book_with_a_library() {
    let result = run("prog2.cbl", WRITES);
    let import = named(&result, "QBOOK");
    assert_eq!((import.kind, import.start_line, import.end_line), (NodeKind::Import, 5, 5));
    assert_eq!(import.signature.as_deref(), Some("COPY 'QBOOK' OF MYLIB."));
    assert_eq!(import.qualified_name, "QPROG::QBOOK");
    assert_eq!(refs(&result, EdgeKind::Imports), [("QBOOK", 5, 7, "QPROG")]);
}
