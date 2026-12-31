// codechi:test rit
use std::path::Path;
use crate::handlers::orphans::OrphansArgs;
use crate::orphans::{run_orphans, OrphansAnswer, OrphansIo, SearchHits};
use crate::report::{OrphansOutput, OrphansReport};
use tool_support::completeness::{Completeness, CompletenessReason, NotIndexedCounts, ReasonKind};
use std::cell::RefCell;
use tool_support::queries_shared::ChangedFile;
use vcs::Revision;
use super::fake_file_reads_tests::FakeFileReads;
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{node, FakeStore};
use super::fake_vcs_tests::FakeVcs;
use vcs::{ChangedPath, ChangeKind, Changes, VcsError};

struct BorrowedIo<'a>(&'a FakeIo);

impl OrphansIo for BorrowedIo<'_> {
    fn pre_image(&self, file: &ChangedFile) -> Option<String> { self.0.pre_image(file) }
    fn source(&self, path: &str) -> Option<String> { self.0.source(path) }
    fn search(&self, pattern: &str, max_hits: usize) -> Result<SearchHits, String> { self.0.search(pattern, max_hits) }
}

fn run(vcs: &FakeVcs, store: &FakeStore, io: &FakeIo, base: Option<&str>, format: Option<&str>) -> OrphansAnswer {
    run_unheld(vcs, store, io, base, format, NotIndexedCounts::default())
}

fn run_unheld(vcs: &FakeVcs, store: &FakeStore, io: &FakeIo, base: Option<&str>, format: Option<&str>, unheld: NotIndexedCounts) -> OrphansAnswer {
    run_orphans(vcs, store, &FakeFileReads, &FakeFileReads, &::source_files::DiskFileSource, &|_| Box::new(BorrowedIo(io)), Path::new("/fixture"), &OrphansArgs { base: base.map(str::to_string), format: format.map(str::to_string) }, unheld).unwrap()
}

#[test]
fn run_orphans_calls_factory_once_with_trimmed_merge_base() {
    let revisions = RefCell::new(Vec::new());
    let vcs = FakeVcs { ancestor: Some(" 0123456789abcdef\n".into()), ..Default::default() };
    let io = FakeIo::default();
    let result = run_orphans(&vcs, &FakeStore::default(), &FakeFileReads, &FakeFileReads, &::source_files::DiskFileSource, &|revision: &Revision| {
        revisions.borrow_mut().push(revision.0.clone());
        Box::new(BorrowedIo(&io))
    }, Path::new("/fixture"), &OrphansArgs { base: Some("base".into()), format: None }, NotIndexedCounts::default()).unwrap();
    let OrphansAnswer::Report { output, .. } = result else { panic!("expected a report, got {result:?}") };
    assert_eq!((output.basis.as_str(), output.merge_base.as_str()), ("base...HEAD", "0123456789abcdef"));
    assert_eq!(*revisions.borrow(), ["0123456789abcdef"]);
}

#[test]
fn run_orphans_does_not_call_factory_on_guidance_failures() {
    let cases = [
        (FakeVcs::default(), None),
        (FakeVcs { exists: false, ..Default::default() }, Some("base")),
        (FakeVcs { ancestor: None, ..Default::default() }, Some("base")),
        (FakeVcs { changes: None, ..Default::default() }, Some("base")),
        (FakeVcs { changes: Some(Changes { paths: vec![ChangedPath { path: "a.ts".into(), kind: ChangeKind::Changed }], patch: None }), ..Default::default() }, Some("base")),
    ];
    for (vcs, base) in cases {
        let calls = RefCell::new(Vec::new());
        let io = FakeIo::default();
        let result = run_orphans(&vcs, &FakeStore::default(), &FakeFileReads, &FakeFileReads, &::source_files::DiskFileSource, &|revision: &Revision| {
            calls.borrow_mut().push(revision.0.clone());
            Box::new(BorrowedIo(&io))
        }, Path::new("/fixture"), &OrphansArgs { base: base.map(str::to_string), format: None }, NotIndexedCounts::default()).unwrap();
        assert!(matches!(&result, OrphansAnswer::Guidance(text) if text.starts_with('✗')), "{result:?}");
        assert!(calls.borrow().is_empty());
    }
}

#[test]
fn missing_base_precedes_invalid_format_and_unknown_ref() {
    let vcs = FakeVcs { exists: false, ..Default::default() };
    assert_eq!(run(&vcs, &FakeStore::default(), &FakeIo::default(), None, Some("xml")), OrphansAnswer::Guidance("✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and HEAD".into()));
}

#[test]
fn invalid_format_precedes_unknown_ref() {
    let vcs = FakeVcs { exists: false, ..Default::default() };
    assert_eq!(run(&vcs, &FakeStore::default(), &FakeIo::default(), Some("bad"), Some("xml")), OrphansAnswer::Guidance("✗ format must be text or json, got \"xml\"".into()));
}

#[test]
fn unknown_ref_precedes_missing_merge_base() {
    let vcs = FakeVcs { exists: false, ancestor: None, ..Default::default() };
    assert_eq!(run(&vcs, &FakeStore::default(), &FakeIo::default(), Some("bad"), None), OrphansAnswer::Guidance("✗ base ref \"bad\" is not in this checkout.\n  In CI, fetch enough history for the merge base: actions/checkout with `fetch-depth: 0`.".into()));
}

#[test]
fn missing_merge_base_precedes_unreadable_diff() {
    let vcs = FakeVcs { ancestor: None, changes: None, ..Default::default() };
    assert_eq!(run(&vcs, &FakeStore::default(), &FakeIo::default(), Some("base"), None), OrphansAnswer::Guidance("✗ \"base\" and HEAD have no merge base in /fixture".into()));
}

#[test]
fn unreadable_diff_is_guidance() {
    let vcs = FakeVcs { changes: None, ..Default::default() };
    assert_eq!(run(&vcs, &FakeStore::default(), &FakeIo::default(), Some("base"), None), OrphansAnswer::Guidance("✗ could not read a diff in /fixture — is this a git repository?".into()));
}

#[test]
fn unread_ranges_in_modified_and_renamed_files_are_refused() {
    for kind in [ChangeKind::Changed, ChangeKind::Renamed { from: "old.ts".into() }] {
        let vcs = FakeVcs { changes: Some(Changes { paths: vec![ChangedPath { path: "a.ts".into(), kind }], patch: None }), ..Default::default() };
        assert_eq!(run(&vcs, &FakeStore::default(), &FakeIo::default(), Some("base"), None), OrphansAnswer::Guidance("✗ git could not read the changed lines of the diff (a very large diff can exceed the buffer the read allows), so no added symbol was checked; narrow the diff and run again".into()));
    }
}

#[test]
fn run_orphans_names_changed_paths_not_read_when_sparse_membership_is_unknown() {
    use shared::test_support::{FileSourceFixture, MemoryFileSource};

    let root = Path::new("/fixture");
    let files = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, false);
    let vcs = FakeVcs {
        root_error: VcsError::Unavailable,
        changes: Some(Changes {
            paths: vec![
                ChangedPath { path: "src/a.ts".into(), kind: ChangeKind::Added },
                ChangedPath { path: "src/b.ts".into(), kind: ChangeKind::Added },
            ],
            patch: Some(String::new()),
        }),
        ..Default::default()
    };
    let io = FakeIo::default();
    let answer = run_orphans(
        &vcs,
        &FakeStore::default(),
        &FakeFileReads,
        &FakeFileReads,
        &files,
        &|_| Box::new(BorrowedIo(&io)),
        root,
        &OrphansArgs { base: Some("base".into()), format: None },
        NotIndexedCounts::default(),
    ).unwrap();
    assert!(matches!(
        &answer,
        OrphansAnswer::ReadGuidance { text, why, used }
            if text.contains("not read") && text.contains("src/a.ts") && text.contains("src/b.ts")
                && why.contains("not read") && used.is_empty()
    ), "{answer:?}");
    assert_eq!(vcs.root_calls.get(), 1);
}

#[test]
fn output_format_is_selected() {
    let vcs = FakeVcs::default(); let store = FakeStore::default(); let io = FakeIo::default();
    let output = |completeness: Completeness| OrphansOutput { basis: "base...HEAD".into(), merge_base: "0123456789abcdef".into(), report: OrphansReport::default(), completeness, index_state: vec![], stale_files: vec![] };
    let unheld_two = Completeness { reasons: vec![CompletenessReason { kind: ReasonKind::NotIndexed, detail: "2 files not in the index".into() }], data_files: 0 };
    let unheld_data = Completeness { reasons: vec![], data_files: 3 };
    let counts = |code, data| NotIndexedCounts { code, data };
    let rows = [(None, counts(0, 0), false, Completeness::default()), (Some("text"), counts(0, 0), false, Completeness::default()), (Some("json"), counts(0, 0), true, Completeness::default()), (None, counts(2, 0), false, unheld_two), (None, counts(0, 3), false, unheld_data)];
    for (format, unheld, json, completeness) in rows {
        assert_eq!(run_unheld(&vcs, &store, &io, Some("base"), format, unheld), OrphansAnswer::Report { output: output(completeness), json }, "{format:?} unheld {unheld:?}");
    }
}

#[test]
fn search_error_becomes_guidance() {
    let vcs = FakeVcs { changes: Some(Changes { paths: vec![ChangedPath { path: "a.ts".into(), kind: ChangeKind::Added }], patch: Some(String::new()) }), ..Default::default() };
    let store = FakeStore { nodes: vec![node("a", "alpha", "function", "a.ts", 1, 1, "typescript")], ..Default::default() };
    let io = FakeIo::default(); io.answers.borrow_mut().push_back(Err("ripgrep unavailable".into()));
    assert_eq!(run(&vcs, &store, &io, Some("base"), None), OrphansAnswer::ReadGuidance { text: "✗ ripgrep unavailable".into(), why: "search cannot run: ripgrep unavailable".into(), used: vec![] });
}

#[test]
fn incomplete_search_becomes_guidance() {
    let vcs = FakeVcs { changes: Some(Changes { paths: vec![ChangedPath { path: "a.ts".into(), kind: ChangeKind::Added }], patch: Some(String::new()) }), ..Default::default() };
    let store = FakeStore { nodes: vec![node("a", "alpha", "function", "a.ts", 1, 1, "typescript")], ..Default::default() };
    let io = FakeIo::default();
    for _ in 0..2 { io.answers.borrow_mut().push_back(Ok(SearchHits { hits: vec![], truncated: true, unread: 0 })); }
    assert_eq!(run(&vcs, &store, &io, Some("base"), None), OrphansAnswer::ReadGuidance { text: "✗ the text-mention search for \"alpha\" dropped hits past its cap and kept none outside the symbol's own span (a file changed during the run?); orphans will not call it orphaned without that check — run it again".into(), why: "the text-mention check could not settle a name".into(), used: vec![] });
}

