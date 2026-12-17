//! A fallback-walked file is counted once, as fallback-only or as failed parse when its record also holds a parse error.

use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ccvcslib::GitVcs;
use ::shared_model::Severity;
use ::store_handle::Store;

use crate::support::{git, temp_tree, write};

// From crates/extract-golden/tests/extract/fixtures/defer_fallback/composition.swift.
const COMPOSITION: &str = "extension StatusEditor {\n    final class EditorStore {\n        typealias EditorClient = AutocompleteService.Client\n          & PostingService.Client\n        var client: (any EditorClient)?\n        func post() -> Bool { validate() }\n        func validate() -> Bool { true }\n    }\n}\nfunc run<T>(body: () throws -> sending T) -> T { fatalError() }\n";

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_fallback_only_cold_build_counts", move || {
        for (name, file, fallback_count, failed_count, no_extractor_count) in [
            ("fallback", Some(("Sources/App/EditorStore.swift", COMPOSITION)), 1, 0, 0),
            ("fallback-with-parse-error", Some(("Sources/App/routes.swift", "app.get(\"todos\", use: index)\nfunc f( {\n")), 0, 1, 0),
            ("clean", None, 0, 0, 0),
        ] {
            let tree = temp_tree(name);
            let root = tree.root.join("repo");
            write(&root, "main.rs", "pub fn clean() {}\n");
            if let Some((path, source)) = file {
                write(&root, path, source);
            }
            git(&root, &["init", "-q"]);
            git(&root, &["add", "."]);
            git(&root, &["commit", "-q", "-m", "fixture"]);
            let vcs = GitVcs::default();
            let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
            let options = IndexOptions { threads: 1, resolve: false, git: Some(&vcs), ..IndexOptions::default() };
            let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
            assert!(result.success && !result.cancelled, "{name}: {result:?}");

            let record = file.map(|(path, _)| store.file_by_path(path).unwrap().unwrap());
            if let Some(record) = &record {
                let errors = record.errors.as_deref().unwrap_or(&[]);
                assert_eq!(errors.iter().filter(|error| error.code.as_deref() == Some("fallback_only")).count(), 1, "{name}: {record:?}");
                if name == "fallback" {
                    assert!(record.node_count > 0, "{name}: {record:?}");
                    assert!(errors.iter().all(|error| error.severity != Severity::Error), "{name}: {record:?}");
                    assert!(errors.iter().all(|error| !matches!(error.code.as_deref(), Some("parse_error" | "parser_error"))), "{name}: {record:?}");
                } else {
                    assert_eq!(errors.iter().filter(|error| error.code.as_deref() == Some("parse_error")).count(), 1, "{name}: {record:?}");
                }
            }
            assert_eq!(store.fallback_only_count().unwrap(), fallback_count, "{name}: {record:?}");
            assert_eq!(store.failed_parse_count().unwrap(), failed_count, "{name}: {record:?}");
            assert_eq!(store.no_extractor_count().unwrap(), no_extractor_count, "{name}: {record:?}");
        }
    });
}
