// codechi:test zit
//! `is_copybook_include`: a COBOL `import` node, and nothing else.

use ::shared::Language;
use ::shared::NodeKind;
use crate::graph::cobol_copybooks::is_copybook_include;
use crate::graph::test_support::node;

#[test]
fn only_a_cobol_import_is_a_copybook_include() {
    assert!(is_copybook_include(&node(
        "i",
        NodeKind::Import,
        "X",
        "X",
        "a.cbl",
        Language::Cobol,
        1
    )));
    assert!(!is_copybook_include(&node(
        "i",
        NodeKind::Import,
        "X",
        "X",
        "a.ts",
        Language::Typescript,
        1
    )));
    assert!(!is_copybook_include(&node(
        "f",
        NodeKind::File,
        "X.cpy",
        "X.cpy",
        "X.cpy",
        Language::Cobol,
        1
    )));
}
