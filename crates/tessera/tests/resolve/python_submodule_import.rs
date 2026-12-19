// codechi:test zit
#[rustfmt::skip]
#[path = "../tools/indexed_repo.rs"]
mod indexed_repo;

#[allow(dead_code)]
#[path = "support/served_name.rs"]
mod served_name;

use ::shared::{EdgeKind, NodeKind};
use ::store::location::database_path;
use ::store::Store;
use indexed_repo::IndexedRepo;

macro_rules! cases {
    ($(($label:ident, $declared:expr, $expected:expr)),+ $(,)?) => {
        $(mod $label {
            use super::*;

            #[test]
            fn zit_resolve_python_submodule_import_from_declared_pytest_root() {
                let mut files = vec![
                    ("lib/dan/__init__.py", ""),
                    ("lib/dan/landing/__init__.py", ""),
                    ("lib/dan/landing/approval/__init__.py", ""),
                    ("lib/dan/landing/approval/records.py", "def record():\n    return 1\n"),
                    ("tests/unit/test_landing_approval_store.py", "from dan.landing.approval import records as approvals\n\ndef test_x():\n    approvals.record()\n"),
                    ("scripts/tool.py", "x = 1\n"),
                ];
                if $declared {
                    files.push(("pyproject.toml", "[tool.pytest.ini_options]\npythonpath = [\"lib\", \"scripts\"]\n"));
                }
                let repo = IndexedRepo::new(stringify!($label), &files);
                let store = Store::open_reader(&database_path(repo.root())).unwrap();
                let imports: Vec<_> = store
                    .nodes_by_file("tests/unit/test_landing_approval_store.py")
                    .unwrap()
                    .into_iter()
                    .flat_map(|node| store.edges_out(&node.id, &[EdgeKind::Imports]).unwrap())
                    .map(|edge| {
                        let target = store.node_by_id(&edge.target).unwrap();
                        (edge, target)
                    })
                    .collect();
                let found = imports.iter().any(|(_, target)| {
                    target.as_ref().is_some_and(|node| {
                        node.kind == NodeKind::File
                            && node.file_path == "lib/dan/landing/approval/records.py"
                    })
                });
                assert_eq!(found, $expected, "{}: import edges: {imports:?}", stringify!($label));
            }
        })+
    };
}

cases!(
    (declared_pytest_root, true, true),
    (no_pyproject, false, false),
);
