//! Fixed-format examples and assertions shared by COBOL extraction tests.
use ::shared_model::{EdgeKind, ExtractionResult, Node, NodeKind, ReferenceKind};

pub(super) const PROGRAM: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. TESTPROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01  WS-TOTALS.\n           05  WS-COUNT            PIC 9(4) VALUE ZERO.\n           88  WS-DONE             VALUE 'Y'.\n       77  WS-FLAG                 PIC X.\n       COPY CVACT01Y.\n       PROCEDURE DIVISION.\n       MAIN-SECTION SECTION.\n       0000-MAIN.\n           PERFORM 1000-INIT\n           PERFORM 2000-PROCESS THRU 2000-EXIT\n           CALL 'CBACT01C' USING WS-TOTALS\n           CALL WS-FLAG\n           GO TO 9999-END\n           .\n       1000-INIT.\n           MOVE ZERO TO WS-COUNT.\n       2000-PROCESS.\n           EXEC CICS LINK PROGRAM('COCOM01C') COMMAREA(WS-TOTALS)\n           END-EXEC.\n       2000-EXIT.\n           EXIT.\n       9999-END.\n           GOBACK.\n";

pub(super) fn extract(path: &str, source: &str) -> ExtractionResult {
    extract_base::tree_sitter::extract_tree_sitter(path, source, &extract_cobol::CobolExtractor)
}

pub(super) fn node<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str, start: u32, end: u32) -> &'a Node {
    let matches: Vec<_> = result.nodes.iter().filter(|n| n.kind == kind && n.name == name).collect();
    assert_eq!(matches.len(), 1, "expected {kind:?} {name}: {:?}", result.nodes);
    let found = matches[0];
    assert_eq!((found.start_line, found.end_line), (start, end), "{name}");
    found
}

pub(super) fn reference(result: &ExtractionResult, kind: EdgeKind, name: &str, line: u32) {
    assert!(result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(kind) && r.reference_name == name && r.line == line), "missing {kind:?} {name}:{line}: {:?}", result.unresolved_references);
}

pub(super) fn contains(result: &ExtractionResult, parent: &Node, child: &Node) {
    assert!(result.edges.iter().any(|e| e.kind == EdgeKind::Contains && e.source == parent.id && e.target == child.id));
}
