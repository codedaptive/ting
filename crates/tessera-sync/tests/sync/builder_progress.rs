//! Cold-build progress through a client and a real builder child.

use std::path::Path;

use ::builder_protocol::InitAnswer;
use index_data::IndexResult;
use index_data::{IndexPhase, IndexProgress};

use crate::builder_process_support::{client_options, BUILDER_NO_WATCH, LIMIT};
use crate::support::{temp_tree, write};
use crate::test_client::TestClient;

fn client(state: &Path) -> TestClient {
    let mut options = client_options(state, LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    TestClient::start(options)
}

fn source_files(repo: &Path) {
    write(repo, "src/lib.rs", "mod a; mod b;\npub fn run() { b::call(); }\n");
    write(repo, "src/a.rs", "pub fn target() {}\n");
    write(repo, "src/b.rs", "pub fn call() { crate::a::target(); }\n");
}

fn assert_build(build: &IndexResult) {
    assert!(build.success, "{build:?}");
    assert_eq!(build.files_indexed, 3, "{build:?}");
}

fn assert_progress(events: &[IndexProgress]) {
    let first = events.first().expect("build must send progress before its reply");
    assert_eq!(first.phase, IndexPhase::Scanning, "{events:?}");
    assert!(events.iter().any(|event| event.phase == IndexPhase::Scanning && event.current == 1 && event.total == 0), "{events:?}");
    // A pulse proper: a report of no count in the same phase as the report before it (a phase's own first report
    // can also be 0 of 0).
    let pulse = |event: &IndexProgress| event.current == 0 && event.total == 0 && event.current_file.is_none();
    assert!(events.windows(2).any(|pair| pulse(&pair[1]) && pair[1].phase == pair[0].phase), "{events:?}");

    let parsing = events.iter().position(|event| event.phase == IndexPhase::Parsing).expect("Parsing phase");
    let resolving = events.iter().position(|event| event.phase == IndexPhase::Resolving).expect("Resolving phase");
    assert!(parsing < resolving, "{events:?}");
    assert!(events[parsing..].iter().all(|event| event.phase != IndexPhase::Scanning), "{events:?}");
    let reports: Vec<_> = events.iter().filter(|event| event.phase == IndexPhase::Parsing && event.total > 0).collect();
    assert!(reports.iter().any(|event| event.current == event.total), "{events:?}");
    assert!(reports.windows(2).all(|pair| pair[0].current * 100 / pair[0].total <= pair[1].current * 100 / pair[1].total), "{events:?}");
}

/// The same progress contract covers initialization and a rebuild, in either folder.
pub(crate) fn cases(cases: &mut crate::Cases) {
    for (name, folder, rebuild) in [
        ("init-progress-default", None, false),
        ("init-progress-named", Some("cg-alt"), false),
        ("index-progress-default", None, true),
        ("index-progress-named", Some("cg-alt"), true),
    ] {
        cases.check(name, move || {
            let tree = temp_tree(name);
            let repo = tree.root.join("repo");
            source_files(&repo);
            let guard = client(&tree.root.join("state"));
            let client = guard.client.as_ref().unwrap();
            let root = repo.to_str().unwrap();
            let thread = std::thread::current().id();
            let mut events = Vec::new();
            let mut report = |event: &IndexProgress| {
                assert_eq!(std::thread::current().id(), thread);
                events.push(event.clone());
            };
            let build = if rebuild {
                let first = client.init_in_with_progress(root, folder, &mut |_| {}).unwrap();
                assert!(matches!(first, InitAnswer::Built { .. }), "{first:?}");
                client.index_in_with_progress(root, folder, false, &mut report).unwrap()
            } else {
                let answer = client.init_in_with_progress(root, folder, &mut report).unwrap();
                let InitAnswer::Built { build, .. } = answer else { panic!("expected Built: {answer:?}") };
                build
            };
            assert_build(&build);
            assert_progress(&events);
            if !rebuild {
                let mut repeated = Vec::new();
                let answer = client.init_in_with_progress(root, folder, &mut |event| repeated.push(event.clone())).unwrap();
                assert!(matches!(answer, InitAnswer::AlreadyInitialized { .. }), "{answer:?}");
                assert!(repeated.is_empty(), "{repeated:?}");
            }
        });
    }
}
