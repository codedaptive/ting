use super::*;

pub(super) fn root() -> &'static Path { Path::new("/fixture") }

pub(crate) fn checkout() -> Repository {
    let vcs = Repository::default();
    vcs.make_repository(root()).unwrap();
    vcs.apply(root(), Step::Write("old.ts", "old")).unwrap();
    vcs.stage_all(root()).unwrap();
    vcs.commit_index(root(), "a", "a@b", "initial").unwrap();
    vcs.apply(root(), Step::Tag("base")).unwrap();
    vcs
}

pub(super) fn failed(method: &'static str) -> Repository {
    let vcs = checkout();
    vcs.apply(root(), Step::Fail(method, VcsError::Unavailable)).unwrap();
    vcs
}

pub(super) fn unreadable(rename: bool) -> Repository {
    let vcs = failed("patch");
    if rename {
        vcs.apply(root(), Step::Remove("old.ts")).unwrap();
        vcs.apply(root(), Step::Write("moved.ts", "old")).unwrap();
    } else {
        vcs.apply(root(), Step::Write("old.ts", "edited")).unwrap();
    }
    vcs.stage_all(root()).unwrap();
    vcs
}

