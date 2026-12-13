//! Python typed-receiver cases, through real extraction/index/store.
//! Its self-attribute case gives the Handler::execute answer at 0.85.
//! An outside write drops the global type, but the fork's lone-method guess still binds at 0.7.

use super::{assert_call, assert_method, assert_unresolved, calls_at, indexed, node};

const BACKEND_FILES: [(&str, &str); 3] = [
    ("queuekit/__init__.py", "from .filesystem_backend import FilesystemBackend\n"),
    ("queuekit/filesystem_backend.py", "class FilesystemBackend:\n    def write(self, value):\n        pass\n    def complete(self, value):\n        pass\n"),
    ("tests/test_backend.py", "from queuekit import FilesystemBackend\ndef test_backend(backend: FilesystemBackend):\n    backend.write(value)\n    backend.complete(value)\n"),
];

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_resolve_python_typed_receiver_constructor_in_with_block_targets_send_at_point_nine", || {
        let (_repo, store) = indexed("py-with-kit", &[
            ("queuekit/__init__.py", "from .kit import QueueKit\n"),
            ("queuekit/kit.py", "class QueueKit:\n    def send(self, job):\n        pass\n"),
            ("app.py", "from queuekit import QueueKit\ndef run(tmp, job):\n    with tmp:\n        kit = QueueKit(tmp)\n        kit.send(job)\n"),
        ]);
        assert_method(&store, "app.py", 5, "queuekit/kit.py", "QueueKit::send");
    }),
    ("rit_resolve_python_typed_receiver_annotation_on_def_line_ending_in_comma_targets_method", || {
        let (_repo, store) = indexed("py-status-comma", &[
            ("status.py", "class ObservationStatus:\n    def is_terminal(self):\n        return True\n"),
            ("app.py", "from status import ObservationStatus\ndef check(status: ObservationStatus,\n          other):\n    return status.is_terminal()\n"),
        ]);
        assert_method(
            &store,
            "app.py",
            4,
            "status.py",
            "ObservationStatus::is_terminal",
        );
    }),
    ("rit_resolve_python_module_instance_uses_lone_method_guess_after_external_production_write", || {
        let source = "class SceneService:\n    def delete(self, value):\n        pass\n_svc = SceneService()\ndef remove(value):\n    _svc.delete(value)\n";
        let (_repo, local) = indexed("py-global-service", &[("svc.py", source)]);
        assert_method(&local, "svc.py", 6, "svc.py", "SceneService::delete");

        let (_repo, written) = indexed(
            "py-written-service",
            &[
                ("svc.py", source),
                ("writer.py", "import svc\nsvc._svc = make()\n"),
            ],
        );
        node(&written, "svc.py", "delete");
        // Fork 4fdda779 name-matcher.ts:25415–25444; probes.txt's rit_py_written_service.
        assert_call(&written, "svc.py", 6, "svc.py", "SceneService::delete");
        let calls = calls_at(&written, "svc.py", 6);
        assert_eq!(calls[0].1.kind, ::shared_model::NodeKind::Method);
        let metadata = calls[0].0.metadata.as_ref().unwrap();
        assert_eq!(
            metadata.get("confidence").and_then(|v| v.as_f64()),
            Some(0.7)
        );
        assert_eq!(
            metadata.get("resolvedBy").and_then(|v| v.as_str()),
            Some("instance-method")
        );
    }),
    ("rit_resolve_python_typed_receiver_parent_fixture_return_type_targets_invoke_at_point_nine", || {
        let (_repo, store) = indexed("py-runner-fixture", &[
            ("cli.py", "class CliRunner:\n    def invoke(self, a):\n        pass\n"),
            ("tests/conftest.py", "import pytest\nfrom cli import CliRunner\n@pytest.fixture\ndef runner():\n    return CliRunner()\n"),
            ("tests/unit/test_x.py", "def test_x(runner):\n    runner.invoke(a)\n"),
        ]);
        assert_method(
            &store,
            "tests/unit/test_x.py",
            2,
            "cli.py",
            "CliRunner::invoke",
        );
    }),
    ("rit_resolve_python_typed_receiver_external_module_does_not_target_project_run", || {
        let (_repo, store) = indexed(
            "py-subprocess-run",
            &[
                (
                    "app.py",
                    "import subprocess\ndef launch(x):\n    subprocess.run(x)\n",
                ),
                (
                    "runner.py",
                    "class Runner:\n    def run(self, x):\n        pass\n",
                ),
            ],
        );
        assert_eq!(
            node(&store, "runner.py", "run").qualified_name,
            "Runner::run"
        );
        assert_unresolved(&store, "app.py", 3, "subprocess.run");
    }),
    ("rit_resolve_python_attr_receiver_self_attribute_targets_handler_execute_at_point_eight_five", || {
        let (_repo, store) = indexed("py-self-handler", &[("app.py",
            "class Handler:\n    def execute(self):\n        pass\nclass Client:\n    def __init__(self):\n        self.h = Handler()\n    def dispatch(self):\n        self.h.execute()\n",
        )]);
        assert_eq!(
            node(&store, "app.py", "execute").qualified_name,
            "Handler::execute"
        );
        assert_call(&store, "app.py", 8, "app.py", "Handler::execute");
        let calls = calls_at(&store, "app.py", 8);
        assert_eq!(
            calls[0]
                .0
                .metadata
                .as_ref()
                .and_then(|m| m.get("confidence"))
                .and_then(|v| v.as_f64()),
            Some(0.85),
            "{calls:?}"
        );
    }),
    ("rit_resolve_python_typed_receiver_reexport_backend_write_is_dropped_but_complete_resolves", || {
        let (_repo, store) = indexed("py-backend-fork-bug", &BACKEND_FILES);
        assert_eq!(
            node(&store, "queuekit/filesystem_backend.py", "write").qualified_name,
            "FilesystemBackend::write"
        );
        assert_unresolved(&store, "tests/test_backend.py", 3, "backend.write");
        assert_method(
            &store,
            "tests/test_backend.py",
            4,
            "queuekit/filesystem_backend.py",
            "FilesystemBackend::complete",
        );
    }),
];

pub(crate) const IGNORED: &[crate::Case] = &[
    // Ignored: "fork bug: driver drops write; correct answer needs restricted typed-local re-export recovery"
    ("rit_resolve_python_typed_receiver_reexport_backend_write_correct_answer", || {
        let (_repo, store) = indexed("py-backend-correct", &BACKEND_FILES);
        assert_method(
            &store,
            "tests/test_backend.py",
            3,
            "queuekit/filesystem_backend.py",
            "FilesystemBackend::write",
        );
    }),
];
