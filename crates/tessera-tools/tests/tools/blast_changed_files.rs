//! tool-support's `changed_files` over real git through `GitVcs`: renames, deletion hunks, a C-quoted path and a
//! project root below the repository's. The expected values are the fork's (blast/diff.ts `changedFiles`, `diffFiles`,
//! `applyHunks` at 4fdda779): post-image ranges, a pure deletion as the line before the gap (0 at the top), paths
//! relative to the project root and limited to it.

use ::tool_support::queries_shared::{changed_files, ChangeStatus, ChangedFile, LineRange};
use ::ccvcslib::GitVcs;

use crate::blast_repo::BlastRepo;

const FIVE: &str = "l1\nl2\nl3\nl4\nl5\n";

fn range(start: u32, end: u32) -> LineRange {
    LineRange { start, end, deletion: false }
}

fn deletion(after: u32) -> LineRange {
    LineRange { start: after, end: after, deletion: true }
}

/// The changed file at `path` among `files`.
fn file<'a>(files: &'a [ChangedFile], path: &str) -> &'a ChangedFile {
    files.iter().find(|f| f.path == path).unwrap_or_else(|| panic!("{path} not in {files:?}"))
}

fn a_committed_rename_with_an_edit_keeps_its_old_path_and_its_ranges() {
    let repo = BlastRepo::new("diff-rename");
    repo.write("a.rs", FIVE);
    repo.commit("one");
    repo.git(&["mv", "a.rs", "b.rs"]);
    repo.write("b.rs", "l1\nL2\nl3\nl4\nl5\n");
    repo.commit("two");
    let set = changed_files(&GitVcs::default(), &repo.root, None).unwrap();
    assert_eq!(set.basis, "HEAD~1...HEAD");
    assert_eq!(set.files.len(), 1, "{:?}", set.files);
    let b = &set.files[0];
    assert_eq!((b.path.as_str(), b.status, b.old_path.as_deref()), ("b.rs", ChangeStatus::Renamed, Some("a.rs")));
    assert_eq!(b.ranges, [range(2, 2)]);
}

fn removed_lines_are_deletion_ranges_at_the_line_before_the_gap() {
    let repo = BlastRepo::new("diff-deletion");
    repo.write("mid.rs", FIVE);
    repo.write("top.rs", FIVE);
    repo.write("gone.rs", FIVE);
    repo.commit("one");
    repo.write("mid.rs", "l1\nl2\nl4\nl5\n");
    repo.write("top.rs", "l2\nl3\nl4\nl5\n");
    std::fs::remove_file(repo.root.join("gone.rs")).unwrap();
    let set = changed_files(&GitVcs::default(), &repo.root, None).unwrap();
    assert_eq!(set.basis, "working tree vs HEAD");
    assert_eq!(file(&set.files, "mid.rs").ranges, [deletion(2)]);
    assert_eq!(file(&set.files, "top.rs").ranges, [deletion(0)]);
    let gone = file(&set.files, "gone.rs");
    assert_eq!((gone.status, gone.ranges.as_slice()), (ChangeStatus::Deleted, &[][..]));
}

fn a_c_quoted_path_keeps_its_ranges() {
    let repo = BlastRepo::new("diff-quoted");
    repo.write("we\"ird.rs", FIVE);
    repo.commit("one");
    repo.write("we\"ird.rs", "l1\nl2\nl3\nL4\nl5\n");
    let set = changed_files(&GitVcs::default(), &repo.root, None).unwrap();
    let quoted = file(&set.files, "we\"ird.rs");
    assert_eq!((quoted.status, quoted.ranges.as_slice()), (ChangeStatus::Modified, &[range(4, 4)][..]));
    assert!(!quoted.ranges_unread);
}

fn a_project_below_the_repository_root_sees_only_its_own_files_relative_to_itself() {
    let repo = BlastRepo::new("diff-relative");
    repo.write("top.rs", FIVE);
    repo.write("sub/x.rs", FIVE);
    repo.commit("one");
    repo.write("top.rs", "l1\nl2\nL3\nl4\nl5\n");
    repo.write("sub/x.rs", "l1\nl2\nl3\nl4\nL5\n");
    let set = changed_files(&GitVcs::default(), &repo.root.join("sub"), None).unwrap();
    let paths: Vec<&str> = set.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["x.rs"]);
    assert_eq!(set.files[0].ranges, [range(5, 5)]);
}

fn a_base_with_no_common_history_reads_no_diff() {
    let repo = BlastRepo::new("diff-unrelated");
    repo.write("a.rs", FIVE);
    repo.commit("one");
    repo.git(&["checkout", "-q", "--orphan", "other"]);
    repo.commit("unrelated root");
    assert_eq!(changed_files(&GitVcs::default(), &repo.root, Some("main")), None);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        a_committed_rename_with_an_edit_keeps_its_old_path_and_its_ranges,
        removed_lines_are_deletion_ranges_at_the_line_before_the_gap,
        a_c_quoted_path_keeps_its_ranges,
        a_project_below_the_repository_root_sees_only_its_own_files_relative_to_itself,
        a_base_with_no_common_history_reads_no_diff,
    );
}
