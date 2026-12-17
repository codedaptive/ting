// codechi:test zit
//! `fresh: true` over the real fresh-sync path: `ccting serve --mcp` (the binary under test) as a host runs
//! it, with the test's own state dir (`CCTING_STATE_DIR`), so the launcher starts that state dir's machine server, whose
//! builder is the ccting binary under test (`ccting builder`), on a committed git repository indexed by
//! `index_repo` (`BlastRepo`). A file written after the index is synced by the builder through the server session's
//! `BuilderFreshSync` before `files` answers: the answer holds the new file and ends `pending=0 fresh=yes`.
//! `ServedSession`'s drop stops the processes the test starts, within the limit stated in `served_session.rs`.
//! Builds on macOS and Linux only, as its fixture `served_session.rs` does, gated at its `mod` in `validation/tools/mod.rs`.

use serde_json::json;

use super::blast_repo::BlastRepo;
use super::served_session::ServedSession;

/// A committed repository holding `src/a.rs`, indexed.
fn indexed_git_repo(label: &str) -> BlastRepo {
    let repo = BlastRepo::new(label);
    repo.write("src/a.rs", "pub fn a() {}\n");
    repo.commit("a");
    repo.index();
    repo
}

#[test]
fn rit_tools_fresh_through_the_real_builder_syncs_an_edit_before_the_answer() {
    let repo = indexed_git_repo("fresh-served");
    let state = repo.root.parent().unwrap().join("state");
    // Declared after `repo`, so its processes are stopped before the temp folder holding the state dir is removed.
    let mut session = ServedSession::start(&repo.root, &state);

    // The first call starts the builder and has it hold the root; the index is already current.
    let before = session.call_text(
        1,
        "files",
        json!({"projectPath": repo.root, "format": "flat"}),
    );
    assert!(before.starts_with("**Files (1)**\n"), "{before}");

    repo.write("src/b.rs", "pub fn b() {}\n");
    let text = session.call_text(
        2,
        "files",
        json!({"projectPath": repo.root, "format": "flat", "fresh": true}),
    );
    assert!(
        text.starts_with("**Files (2)**\n"),
        "the builder synced the edit before the answer: {text}"
    );
    assert!(text.contains("- src/b.rs ("), "{text}");
    let footer = text.lines().last().unwrap();
    assert!(footer.starts_with("Checkpoint: "), "{text}");
    assert!(footer.ends_with(" pending=0 fresh=yes"), "{text}");

    session.assert_served_by_the_server();
}
