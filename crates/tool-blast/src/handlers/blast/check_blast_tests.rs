// codechi:test rit
use super::{check_blast, BlastArgs};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use vcs::{ChangeKind, ChangedPath, Changes, ChangesSince, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

struct FakeVcs {
    known: bool,
    readable: bool,
}

impl Vcs for FakeVcs {
    fn resolve_revision(&self, _: &Path, _: &str) -> Result<Option<Revision>, VcsError> {
        Ok(self.known.then(|| Revision("abc123".into())))
    }
    fn changes(&self, _: &Path, _: &ChangesSince) -> Result<Option<Changes>, VcsError> {
        if !self.readable { return Err(VcsError::Unavailable); }
        Ok(Some(Changes { paths: vec![ChangedPath { path: "src/a.rs".into(), kind: ChangeKind::Changed }], patch: None }))
    }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { Err(VcsError::Unavailable) }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { Err(VcsError::Unavailable) }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { Err(VcsError::Unavailable) }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { Err(VcsError::Unavailable) }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { Err(VcsError::Unavailable) }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { Err(VcsError::Unavailable) }
}

const ROOT: &str = "/work/repo";
const DEPTH_GUIDANCE: &str = "✗ --depth must be a positive number or \"all\", got";

fn vcs() -> FakeVcs { FakeVcs { known: true, readable: true } }

#[test]
fn checks_answer_each_failure_with_its_guidance() {
    let rows: [(&str, FakeVcs, BlastArgs, String); 8] = [
        ("bad format before depth or diff", FakeVcs { known: false, readable: false },
            BlastArgs { format: Some("yaml".into()), depth: Some(json!("0")), base: Some("x".into()), ..Default::default() },
            "✗ --format must be text, markdown or json, got \"yaml\"".into()),
        ("depth 0", vcs(), BlastArgs { depth: Some(json!("0")), ..Default::default() }, format!("{DEPTH_GUIDANCE} \"0\"")),
        ("depth -1", vcs(), BlastArgs { depth: Some(json!("-1")), ..Default::default() }, format!("{DEPTH_GUIDANCE} \"-1\"")),
        ("depth abc", vcs(), BlastArgs { depth: Some(json!("abc")), ..Default::default() }, format!("{DEPTH_GUIDANCE} \"abc\"")),
        ("depth empty", vcs(), BlastArgs { depth: Some(json!("")), ..Default::default() }, format!("{DEPTH_GUIDANCE} \"\"")),
        ("bad depth before base", FakeVcs { known: false, readable: true },
            BlastArgs { depth: Some(json!("0")), base: Some("origin/main".into()), ..Default::default() },
            format!("{DEPTH_GUIDANCE} \"0\"")),
        ("unknown base", FakeVcs { known: false, readable: true },
            BlastArgs { base: Some("origin/main".into()), ..Default::default() },
            "✗ base ref \"origin/main\" is not in this checkout.\n  In CI, fetch enough history for the merge base: actions/checkout with `fetch-depth: 0`.".into()),
        ("unreadable diff", FakeVcs { known: true, readable: false }, BlastArgs::default(),
            "✗ could not read a diff in /work/repo — is this a git repository?".into()),
    ];
    for (name, vcs, args, expected) in rows {
        assert_eq!(check_blast(&vcs, Path::new(ROOT), &args), Err(expected), "{name}");
    }
}

#[test]
fn checks_resolve_the_format() {
    for (raw, expected) in [(None, "text"), (Some("text"), "text"), (Some("markdown"), "markdown"), (Some("json"), "json")] {
        let args = BlastArgs { format: raw.map(String::from), ..Default::default() };
        assert_eq!(check_blast(&vcs(), Path::new(ROOT), &args).unwrap().format, expected, "{raw:?}");
    }
}

#[test]
fn checks_resolve_the_depth() {
    let rows: [(Option<Value>, Option<u32>); 7] = [
        (None, Some(2)),
        (Some(json!("all")), None),
        (Some(json!("FULL")), None),
        (Some(json!("max")), None),
        (Some(json!(3)), Some(3)),
        (Some(json!("2.7")), Some(2)),
        (Some(json!(1.5)), Some(1)),
    ];
    for (raw, expected) in rows {
        let args = BlastArgs { depth: raw.clone(), ..Default::default() };
        assert_eq!(check_blast(&vcs(), Path::new(ROOT), &args).unwrap().depth, expected, "{raw:?}");
    }
}

#[test]
fn checks_read_the_diff() {
    let checked = check_blast(&vcs(), Path::new(ROOT), &BlastArgs::default()).unwrap();
    assert_eq!(checked.diff.basis, "working tree vs HEAD");
    let paths: Vec<&str> = checked.diff.files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(paths, ["src/a.rs"]);
}
