use resolve_context_memory::disk_context;
use resolve_base_model::{test_support::uref, types::UnresolvedRef};
use resolve_base_python::is_python_from_import_module;
use shared_model::{EdgeKind, Language, ReferenceKind};

fn reference(file: &str, name: &str, line: u32, column: u32) -> UnresolvedRef {
    let mut r = uref("source", name, EdgeKind::Imports.into(), file, Language::Python, line);
    r.column = column;
    r
}

#[test]
fn zut_from_import_detection_and_continuation() {
    // name-matcher.ts:26035-26048; columns are UTF-16, lines are 1-based.
    let ctx = disk_context(&[("a.py", "from pkg import X\nfrom pkg \\\n  import Y\nimport pkg\nif x == \"é\": from pkg import Z\nfrom pkg_extra import Z\n".into())]);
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
fn continuations_stop_after_three_more_lines() {
    // name-matcher.ts:26042: a `\` continues onto at most three more lines; the name on the fourth line is read.
    let ctx = disk_context(&[("a.py", "from \\\n\\\n\\\npkg import X\n".into())]);
    assert!(is_python_from_import_module(&reference("a.py", "pkg", 1, 0), &ctx));
    // name-matcher.ts:26042: after three continued lines the reading stops; the name on the fifth line is not read.
    let ctx = disk_context(&[("a.py", "from \\\n\\\n\\\n\\\npkg import X\n".into())]);
    assert!(!is_python_from_import_module(&reference("a.py", "pkg", 1, 0), &ctx));
}
