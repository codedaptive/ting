// codechi:test rit
use std::path::Path;

use super::build_size_of::build_size_of;
use crate::BuildSize;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::WorkingCopyFiles;

#[test]
fn fewer_than_one_thousand_tracked_files_make_a_small_build() {
    for (count, expected) in [(999, BuildSize::Small), (1_000, BuildSize::Large), (3, BuildSize::Small)] {
        let vcs = FakeVcs {
            files: Box::new(move |_| {
                Ok(WorkingCopyFiles {
                    tracked: (0..count).map(|i| format!("{i}.rs")).collect(),
                    nested: vec![],
                    untracked: vec![],
                })
            }),
            ..FakeVcs::default()
        };
        assert_eq!(build_size_of(&vcs, Path::new("repo")), expected, "{count} tracked files");
    }
}
