// codechi:test rit
//! `is_python_from_import_module`: the module of a `from X import`, at the reference's line and UTF-16 column.

use super::is_python_from_import_module::is_python_from_import_module;
use super::test_fixture::project;
use super::test_fixture::python_ref as reference;
use ::shared::{EdgeKind, Language, ReferenceKind};

#[test]
fn zut_from_import_detection_and_continuation() {
    // name-matcher.ts:26035-26048; columns are UTF-16, lines are 1-based.
    let ctx = project(&[("a.py", "from pkg import X\nfrom pkg \\\n  import Y\nimport pkg\nif x == \"é\": from pkg import Z\nfrom pkg_extra import Z\n")], vec![]);
    assert!(is_python_from_import_module(&reference("a.py", "pkg", 1, 0), &ctx));
    assert!(is_python_from_import_module(&reference("a.py", "pkg", 2, 0), &ctx));
    assert!(!is_python_from_import_module(&reference("a.py", "pkg", 4, 0), &ctx));
    assert!(is_python_from_import_module(&reference("a.py", "pkg", 5, 13), &ctx));
    assert!(!is_python_from_import_module(&reference("a.py", "pkg", 6, 0), &ctx));
    let mut call = reference("a.py", "pkg", 1, 0);
    call.reference_kind = ReferenceKind::Edge(EdgeKind::Calls);
    assert!(!is_python_from_import_module(&call, &ctx));
    call.reference_kind = ReferenceKind::Edge(EdgeKind::Imports);
    call.language = Language::Typescript;
    assert!(!is_python_from_import_module(&call, &ctx));
}

#[test]
fn zut_three_continuations_reach_the_module_name() {
    // name-matcher.ts:26042: a `\` continues onto at most three more lines; the name on the fourth line is read.
    let ctx = project(&[("a.py", "from \\\n\\\n\\\npkg import X\n")], vec![]);
    assert!(is_python_from_import_module(&reference("a.py", "pkg", 1, 0), &ctx));
}

#[test]
fn zut_four_continuations_do_not_reach_the_module_name() {
    // name-matcher.ts:26042: after three continued lines the reading stops; the name on the fifth line is not read.
    let ctx = project(&[("a.py", "from \\\n\\\n\\\n\\\npkg import X\n")], vec![]);
    assert!(!is_python_from_import_module(&reference("a.py", "pkg", 1, 0), &ctx));
}
