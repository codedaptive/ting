// codechi:test zit
// Fork 4fdda779 languages/python.ts:76-86: extractImport; its `return null` is the core fallback (`Absent`).
use super::parse_python_tests::{first_of_kind, parse};
use super::python_import::python_import;
use crate::tree_sitter::{ImportHookOutcome, WalkSource};

#[test]
fn zut_only_a_from_import_with_a_module_is_handled() {
    for (source, kind, expected) in [
        ("from pkg.mod import x\n", "import_from_statement", Some(("pkg.mod", "from pkg.mod import x"))),
        ("from . import y\n", "import_from_statement", Some((".", "from . import y"))),
        ("import os, sys\n", "import_statement", None),
    ] {
        let tree = parse(source);
        let node = first_of_kind(tree.root_node(), kind);
        let outcome = match python_import(node, &WalkSource::utf8(source)) {
            ImportHookOutcome::Handled(info) => {
                assert!(!info.handled_refs, "{source:?}");
                Some((info.module_name, info.signature))
            }
            ImportHookOutcome::Absent => None,
            ImportHookOutcome::Declined => panic!("{source:?} declined"),
        };
        assert_eq!(outcome.as_ref().map(|(m, s)| (m.as_str(), s.as_str())), expected, "{source:?}");
    }
}
