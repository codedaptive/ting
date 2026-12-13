//! Five real extraction -> Python import chase -> persisted Store outcomes.
//! Fixtures and literal answers follow the producer's recorded fork cases 1d–4d and the case-6 package subset.

use crate::promoted_rits::fixture;

use ::shared_model::{EdgeKind, NodeKind};
use fixture::Indexed;

fn answer(
    index: &Indexed,
    kind: EdgeKind,
    site: (u32, u32),
    reference: &str,
    target: (&str, &str),
    confidence: f64,
    by: &str,
) {
    let edges = if kind == EdgeKind::Calls {
        index.outgoing("main.py", "run", kind)
    } else {
        index.edges("main.py", kind)
    };
    let matching: Vec<_> = edges
        .iter()
        .filter(|(edge, _)| {
            edge.line == Some(site.0)
                && edge.column == Some(site.1)
                && edge
                    .metadata
                    .as_ref()
                    .and_then(|m| m.get("refName"))
                    .and_then(|v| v.as_str())
                    == Some(reference)
        })
        .collect();
    assert_eq!(
        matching.len(),
        1,
        "one {kind:?} for {reference} at {site:?}: {edges:?}"
    );
    let (edge, node) = matching[0];
    assert_eq!(
        (node.file_path.as_str(), node.qualified_name.as_str()),
        target
    );
    let metadata = edge
        .metadata
        .as_ref()
        .expect("persisted resolution metadata");
    assert_eq!(
        metadata.get("confidence").and_then(|v| v.as_f64()),
        Some(confidence)
    );
    assert_eq!(
        metadata.get("resolvedBy").and_then(|v| v.as_str()),
        Some(by)
    );
    assert_eq!(index.store.counts().unwrap().pending_references, 0);
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_python_package_barrel_chases_call_and_import_to_foo_despite_a_decoy", || {
        let index = Indexed::new(
            "python-chase-package-14275",
            &[
                (
                    "main.py",
                    "from pkg import foo\n\n\ndef run():\n    foo()\n",
                ),
                ("pkg/__init__.py", "from .impl import foo\n"),
                ("pkg/impl.py", "def foo():\n    return 1\n"),
                ("other/thing.py", "def foo():\n    return 2\n"),
            ],
        );
        assert_eq!(
            index.named("other/thing.py", "foo").kind,
            NodeKind::Function
        );
        answer(
            &index,
            EdgeKind::Calls,
            (5, 4),
            "foo",
            ("pkg/impl.py", "foo"),
            0.9,
            "import",
        );
        answer(
            &index,
            EdgeKind::Imports,
            (1, 16),
            "foo",
            ("pkg/impl.py", "foo"),
            0.9,
            "import",
        );
    }),
    ("rit_python_barrel_alias_chases_renamed_to_the_original_bar_definition", || {
        let index = Indexed::new(
            "python-chase-alias-14275",
            &[
                (
                    "main.py",
                    "from pkg import renamed\n\n\ndef run():\n    renamed()\n",
                ),
                ("pkg/__init__.py", "from .impl import bar as renamed\n"),
                ("pkg/impl.py", "def bar():\n    return 1\n"),
                ("other/thing.py", "def bar():\n    return 3\n"),
            ],
        );
        assert_eq!(
            index.named("other/thing.py", "bar").kind,
            NodeKind::Function
        );
        answer(
            &index,
            EdgeKind::Calls,
            (5, 4),
            "renamed",
            ("pkg/impl.py", "bar"),
            0.9,
            "import",
        );
        answer(
            &index,
            EdgeKind::Imports,
            (1, 16),
            "renamed",
            ("pkg/impl.py", "bar"),
            0.9,
            "import",
        );
    }),
    ("rit_python_star_all_filters_import_chase_but_keeps_name_fallback", || {
        let index = Indexed::new("python-chase-star-14275", &[
            ("main.py", "from pkg import shown, hidden\n\n\ndef run():\n    shown()\n    hidden()\n"),
            ("pkg/__init__.py", "from .more import *\n"),
            ("pkg/more.py", "__all__ = [\"shown\"]\n\n\ndef shown():\n    return 1\n\n\ndef hidden():\n    return 2\n"),
            ("other/thing.py", "def hidden():\n    return 3\n"),
        ]);
        assert_eq!(
            index.named("pkg/more.py", "hidden").kind,
            NodeKind::Function
        );
        answer(
            &index,
            EdgeKind::Calls,
            (5, 4),
            "shown",
            ("pkg/more.py", "shown"),
            0.9,
            "import",
        );
        answer(
            &index,
            EdgeKind::Imports,
            (1, 16),
            "shown",
            ("pkg/more.py", "shown"),
            0.9,
            "import",
        );
        answer(
            &index,
            EdgeKind::Calls,
            (6, 4),
            "hidden",
            ("other/thing.py", "hidden"),
            0.4,
            "exact-match",
        );
        // A fallback edge may have kind Imports; it must not claim the import-chase answer filtered by __all__.
        for (edge, _) in index.edges("main.py", EdgeKind::Imports) {
            let metadata = edge
                .metadata
                .as_ref()
                .expect("persisted import-reference answer");
            if metadata.get("refName").and_then(|v| v.as_str()) == Some("hidden") {
                assert_eq!(
                    metadata.get("resolvedBy").and_then(|v| v.as_str()),
                    Some("exact-match")
                );
            }
        }
    }),
    ("rit_python_commented_and_docstring_reexports_do_not_bind_but_name_fallback_survives", || {
        let index = Indexed::new(
            "python-chase-comment-14275",
            &[
                (
                    "main.py",
                    "from pkg import phantom\n\n\ndef run():\n    phantom()\n",
                ),
                (
                    "pkg/__init__.py",
                    "# from .ghost import phantom\n\"\"\"\nfrom .ghost import phantom\n\"\"\"\n",
                ),
                ("pkg/ghost.py", "def phantom():\n    return 1\n"),
                ("other/thing.py", "def phantom():\n    return 3\n"),
            ],
        );
        assert_eq!(
            index.named("pkg/ghost.py", "phantom").kind,
            NodeKind::Function
        );
        assert!(index.edges("pkg/__init__.py", EdgeKind::Imports).is_empty());
        answer(
            &index,
            EdgeKind::Calls,
            (5, 4),
            "phantom",
            ("other/thing.py", "phantom"),
            0.4,
            "exact-match",
        );
        // The caller may still obtain a name-match Imports edge; no phantom edge is an import-chase answer.
        for (edge, _) in index.edges("main.py", EdgeKind::Imports) {
            let metadata = edge
                .metadata
                .as_ref()
                .expect("persisted import-reference answer");
            if metadata.get("refName").and_then(|v| v.as_str()) == Some("phantom") {
                assert_eq!(
                    metadata.get("resolvedBy").and_then(|v| v.as_str()),
                    Some("exact-match")
                );
            }
        }
    }),
    ("rit_python_package_binding_beats_a_namesake_submodule_and_certs_import_targets_a_file", || {
        let index = Indexed::new(
            "python-chase-package-binding-14275",
            &[
                (
                    "main.py",
                    "from pkg import certs, helper\n\n\ndef run():\n    helper()\n",
                ),
                (
                    "pkg/__init__.py",
                    "from . import certs\nfrom .bound import helper\n",
                ),
                ("pkg/certs.py", "def where():\n    return 1\n"),
                ("pkg/bound.py", "def helper():\n    return 1\n"),
                ("pkg/helper.py", "def helper():\n    return 2\n"),
            ],
        );
        assert_eq!(
            index.named("pkg/helper.py", "helper").kind,
            NodeKind::Function
        );
        answer(
            &index,
            EdgeKind::Calls,
            (5, 4),
            "helper",
            ("pkg/bound.py", "helper"),
            0.9,
            "import",
        );
        answer(
            &index,
            EdgeKind::Imports,
            (1, 23),
            "helper",
            ("pkg/bound.py", "helper"),
            0.9,
            "import",
        );
        answer(
            &index,
            EdgeKind::Imports,
            (1, 16),
            "certs",
            ("pkg/certs.py", "pkg/certs.py"),
            0.9,
            "import",
        );
        let certs: Vec<_> = index
            .edges("main.py", EdgeKind::Imports)
            .into_iter()
            .filter(|(_, node)| node.file_path == "pkg/certs.py")
            .collect();
        assert_eq!(certs.len(), 1);
        assert_eq!(certs[0].1.kind, NodeKind::File);
    }),
];
