// codechi:test rit
//! `is_cobol_copybook_ref`: a COBOL `imports` reference only (import-resolver.ts:1923-1925).

use super::is_cobol_copybook_ref;
use crate::test_support::uref;
use ::shared::{EdgeKind, Language, ReferenceKind};

#[test]
fn zut_only_a_cobol_imports_reference_is_a_copybook_ref() {
    for (language, kind, expected) in [
        (Language::Cobol, EdgeKind::Imports, true),
        (Language::Cobol, EdgeKind::Calls, false),
        (Language::C, EdgeKind::Imports, false),
    ] {
        let r = uref("main", "PAUTBPCB", ReferenceKind::Edge(kind), "MAIN.cbl", language, 1);
        assert_eq!(is_cobol_copybook_ref(&r), expected, "{language:?} {kind:?}");
    }
}
