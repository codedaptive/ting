//! Python extraction, resolve's module-import strategy, and index/store agree on module file edges.
//! Cases: the Python module-import cases below. The scoped-sync case pins the documented current limit, not a
//! promise to reopen imports when Python roots change.

use super::fixture::Indexed;
use ::index_engine::sync_paths;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::watcher_bursts::ChangeSet;

fn queuekit() -> Indexed {
    Indexed::new(
        "rit-fo6a-queuekit",
        &[
            (
                "packages/kits/QueueKit/python/pyproject.toml",
                "[project]\nname = 'queuekit'\nversion = '0.1.0'\n",
            ),
            (
                "packages/kits/QueueKit/python/queuekit/__init__.py",
                "from .job import Job\n",
            ),
            (
                "packages/kits/QueueKit/python/queuekit/job.py",
                "class Job:\n    pass\n",
            ),
            (
                "packages/kits/QueueKit/python/tests/test_job.py",
                "from queuekit.job import Job\n",
            ),
            (
                "packages/kits/QueueKit/python/tests/test_package.py",
                "from queuekit import (\n    Job,\n)\n",
            ),
            (
                "packages/kits/QueueKit/python/tests/test_external.py",
                "import queuekit\nfrom os.path import join\n",
            ),
            ("os/__init__.py", ""),
            ("os/path.py", "def join(a, b):\n    return a + b\n"),
        ],
    )
}

fn assert_import(index: &Indexed, from: &str, module: &str, target: &str) {
    let edges = index.module_imports(from, module);
    assert_eq!(edges.len(), 1, "one edge for module {module}: {edges:?}");
    assert_eq!(edges[0].1.file_path, target);
    let metadata = edges[0].0.metadata.as_ref().unwrap();
    assert_eq!(
        metadata.get("confidence").and_then(|v| v.as_f64()),
        Some(0.9)
    );
    assert_eq!(
        metadata.get("resolvedBy").and_then(|v| v.as_str()),
        Some("import")
    );
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_python_relative_import_targets_the_sibling_module_file", || {
        let index = queuekit();
        assert_import(
            &index,
            "packages/kits/QueueKit/python/queuekit/__init__.py",
            ".job",
            "packages/kits/QueueKit/python/queuekit/job.py",
        );
    }),
    ("rit_python_service_root_import_from_tests_targets_the_module_file", || {
        let index = queuekit();
        assert_import(
            &index,
            "packages/kits/QueueKit/python/tests/test_job.py",
            "queuekit.job",
            "packages/kits/QueueKit/python/queuekit/job.py",
        );
    }),
    ("rit_python_parenthesized_package_import_targets_the_package_file", || {
        let index = queuekit();
        assert_import(
            &index,
            "packages/kits/QueueKit/python/tests/test_package.py",
            "queuekit",
            "packages/kits/QueueKit/python/queuekit/__init__.py",
        );
    }),
    ("rit_python_bare_package_import_targets_the_package_file_and_stdlib_binds_none", || {
        let index = queuekit();
        assert_import(
            &index,
            "packages/kits/QueueKit/python/tests/test_external.py",
            "queuekit",
            "packages/kits/QueueKit/python/queuekit/__init__.py",
        );
        assert!(index.store.file_by_path("os/path.py").unwrap().is_some());
        assert!(
            index
                .module_imports(
                    "packages/kits/QueueKit/python/tests/test_external.py",
                    "os.path"
                )
                .is_empty(),
            "os.path must not bind a project file"
        );
    }),
    ("rit_python_two_concrete_project_roots_leave_the_import_ambiguous", || {
        let index = Indexed::new(
            "rit-fo6a-ambiguous",
            &[
                ("app/use.py", "from pkg.m import Name\n"),
                ("a/pyproject.toml", "[project]\nname = 'a'\n"),
                ("a/pkg/__init__.py", ""),
                ("a/pkg/m.py", "class Name:\n    pass\n"),
                ("b/pyproject.toml", "[project]\nname = 'b'\n"),
                ("b/pkg/__init__.py", ""),
                ("b/pkg/m.py", "class Name:\n    pass\n"),
            ],
        );
        assert!(index.module_imports("app/use.py", "pkg.m").is_empty());
    }),
    ("rit_python_scoped_add_does_not_reopen_an_unchanged_importer", || {
        let before = [
            ("pyproject.toml", "[project]\nname = 'queuekit'\n"),
            ("queuekit/__init__.py", ""),
            ("tests/use.py", "from queuekit.job import Job\n"),
        ];
        let index = Indexed::new("rit-fo6a-scoped", &before);
        assert!(index
            .module_imports("tests/use.py", "queuekit.job")
            .is_empty());
        index.write("queuekit/job.py", "class Job:\n    pass\n");
        let options = IndexOptions {
            threads: 1,
            indexed_at: Some(1_001),
            ..IndexOptions::default()
        };
        let changes = ChangeSet {
            added: vec!["queuekit/job.py".into()],
            ..ChangeSet::default()
        };
        let result = sync_paths(
            &index.root,
            &index.store,
            &changes,
            &options,
            None,
            &mut NoSearchSink,
            &mut |_| {},
            None,
        )
        .unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(result.added, ["queuekit/job.py"]);
        assert!(
            index
                .module_imports("tests/use.py", "queuekit.job")
                .is_empty(),
            "the unchanged importer was not reopened"
        );
        let mut after = before.to_vec();
        after.push(("queuekit/job.py", "class Job:\n    pass\n"));
        let cold = Indexed::new("rit-fo6a-scoped-cold", &after);
        assert_import(&cold, "tests/use.py", "queuekit.job", "queuekit/job.py");
    }),
];
