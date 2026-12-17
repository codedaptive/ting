//! Python attribute-receiver cases 2-6: real index_repo extraction and resolution, then stored call/metadata reads.
//! The re-export negative preserves the fork's answer; it does not claim the correct Python answer.

use super::{assert_call, assert_unresolved, calls_at, indexed, node};
use ::shared_model::NodeKind;
use ::store_location::database_path;
use ::store_handle::Store;

const SUFFIX_FILES: [(&str, &str); 2] = [
    (
        "app/moot_memory/moot_memory.py",
        "class MootMemoryHandler:\n    def execute(self):\n        pass\n",
    ),
    (
        "use.py",
        "from moot_memory import MootMemoryHandler\nclass Client:\n    def __init__(self):\n        self.h = MootMemoryHandler()\n    def dispatch(self):\n        self.h.execute()\n",
    ),
];

fn assert_attr_call(store: &Store, file: &str, line: u32, target_file: &str, qualified: &str) {
    assert_call(store, file, line, target_file, qualified);
    let calls = calls_at(store, file, line);
    assert_eq!(calls[0].1.kind, NodeKind::Method);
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
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_resolve_python_attr_receiver_suffix_from_import_targets_method_at_point_eight_five", || {
        let (_repo, store) = indexed("py-attr-suffix", &SUFFIX_FILES);
        assert_attr_call(
            &store,
            "use.py",
            6,
            "app/moot_memory/moot_memory.py",
            "MootMemoryHandler::execute",
        );
    }),
    ("rit_resolve_python_attr_receiver_relative_from_import_write_is_not_builtin_dropped", || {
        let (_repo, store) = indexed("py-attr-relative-write", &[
            ("queuekit/__init__.py", ""),
            ("queuekit/filesystem_backend.py", "class FilesystemBackend:\n    def write(self, value):\n        pass\n"),
            ("queuekit/queue.py", "from .filesystem_backend import FilesystemBackend\nclass Queue:\n    def __init__(self):\n        self.backend = FilesystemBackend()\n    def run(self, value):\n        self.backend.write(value)\n"),
        ]);
        assert_attr_call(
            &store,
            "queuekit/queue.py",
            6,
            "queuekit/filesystem_backend.py",
            "FilesystemBackend::write",
        );
    }),
    ("rit_resolve_python_attr_receiver_reexported_class_keeps_the_fork_no_edge", || {
        let (_repo, store) = indexed("py-attr-reexport-fork", &[
            ("pkg/__init__.py", "from .handler import Handler\n"),
            ("pkg/handler.py", "class Handler:\n    def execute(self):\n        pass\n"),
            ("use.py", "from pkg import Handler\nclass Client:\n    def __init__(self):\n        self.h = Handler()\n    def dispatch(self):\n        self.h.execute()\n"),
        ]);
        assert_eq!(
            node(&store, "pkg/handler.py", "execute").qualified_name,
            "Handler::execute"
        );
        assert_unresolved(&store, "use.py", 6, "self.h.execute");
    }),
    ("rit_resolve_python_attr_receiver_list_attribute_does_not_borrow_project_append", || {
        let (_repo, store) = indexed("py-attr-list", &[
            ("decoy.py", "class Decoy:\n    def append(self, value):\n        pass\n"),
            ("use.py", "class Client:\n    def __init__(self):\n        self.data = []\n    def add(self, value):\n        self.data.append(value)\n"),
        ]);
        assert_eq!(
            node(&store, "decoy.py", "append").qualified_name,
            "Decoy::append"
        );
        assert_unresolved(&store, "use.py", 5, "self.data.append");
    }),
    ("rit_resolve_python_attr_receiver_type_from_survives_reopening_the_real_store", || {
        // The fork records the external owner's file, not the suffix-imported method's file.
        let (repo, store) = indexed("py-attr-type-from-store", &[
            ("config.py", "class Handler:\n    def execute(self):\n        pass\nclass Config:\n    client: Handler\n"),
            ("use.py", "from config import Config\ndef run():\n    cfg: Config = make()\n    cfg.client.execute()\n"),
        ]);
        assert_attr_call(&store, "use.py", 4, "config.py", "Handler::execute");
        drop(store);
        let reopened =
            Store::open_reader(&database_path(repo.root())).expect("reopen the real index store");
        assert_attr_call(&reopened, "use.py", 4, "config.py", "Handler::execute");
        let calls = calls_at(&reopened, "use.py", 4);
        assert_eq!(
            calls[0].0.metadata.as_ref().and_then(|m| m.get("typeFrom")),
            Some(&serde_json::json!(["config.py"]))
        );
    }),
];
