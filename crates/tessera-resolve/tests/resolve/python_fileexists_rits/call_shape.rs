//! Python bare-call filtering through index_repo -> resolve -> Store.

use super::{assert_call, assert_unresolved, indexed, node};
use ::shared_model::NodeKind;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_resolve_python_call_shape_module_tuple_binding_blocks_other_scripts_red", || {
        let bound = "red, green = (lambda s: s, lambda s: s)\nred(\"x\")\n";
        let target = "red = lambda s: s\n";
        // Tuple targets mint no symbol in either extractor. The other script must supply
        // a single-name variable so the caller's local-binding rejection has a real candidate to reject.
        for (caller, target_file) in [("a.py", "b.py"), ("b.py", "a.py")] {
            let (_repo, store) = indexed("py-tuple-bound", &[(caller, bound), (target_file, target)]);
            assert_eq!(node(&store, target_file, "red").kind, NodeKind::Variable);
            assert_unresolved(&store, caller, 2, "red");

            // Remove only the caller's binding, leaving the same real cross-file candidate.
            let (_unbound_repo, unbound) = indexed(
                "py-tuple-unbound",
                &[(caller, "red(\"x\")\n"), (target_file, target)],
            );
            assert_call(&unbound, caller, 1, target_file, "red");
        }
    }),
    ("rit_resolve_python_call_shape_external_import_drops_get_but_project_imports_keep_it", || {
        let definition = "def get(url):\n    return url\n";
        let (_repo, external) = indexed(
            "py-external-get",
            &[
                (
                    "app.py",
                    "from requests import get\ndef fetch(url):\n    return get(url)\n",
                ),
                ("mypkg/util.py", definition),
            ],
        );
        node(&external, "mypkg/util.py", "get");
        assert_unresolved(&external, "app.py", 3, "get");

        for import in ["from .util import get", "from mypkg.util import get"] {
            let source = format!("{import}\ndef fetch(url):\n    return get(url)\n");
            let (_repo, store) = indexed(
                "py-project-get",
                &[
                    ("mypkg/__init__.py", ""),
                    ("mypkg/app.py", &source),
                    ("mypkg/util.py", definition),
                ],
            );
            assert_call(&store, "mypkg/app.py", 3, "mypkg/util.py", "get");
        }
    }),
    ("rit_resolve_python_call_shape_parameter_keeps_parent_fixture_not_sibling_fixture", || {
        let fixture = "import pytest\n@pytest.fixture\ndef client():\n    return object()\n";
        let test = "def test_x(client):\n    client()\n";
        let (_repo, parent) = indexed(
            "py-parent-client",
            &[
                ("tests/conftest.py", fixture),
                ("tests/unit/test_x.py", test),
            ],
        );
        assert_call(
            &parent,
            "tests/unit/test_x.py",
            2,
            "tests/conftest.py",
            "client",
        );

        let (_repo, sibling) = indexed(
            "py-sibling-client",
            &[
                ("tests/other/conftest.py", fixture),
                ("tests/unit/test_x.py", test),
            ],
        );
        node(&sibling, "tests/other/conftest.py", "client");
        assert_unresolved(&sibling, "tests/unit/test_x.py", 2, "client");
    }),
    ("rit_resolve_python_call_shape_bare_call_never_targets_a_method_even_inside_that_method", || {
        let (_repo, store) = indexed("py-bare-method", &[("app.py",
            "class Widget:\n    def only_method(self):\n        only_method()\ndef run():\n    only_method()\n",
        )]);
        assert_eq!(
            node(&store, "app.py", "only_method").qualified_name,
            "Widget::only_method"
        );
        assert_unresolved(&store, "app.py", 3, "only_method");
        assert_unresolved(&store, "app.py", 5, "only_method");
    }),
];
