// codechi:test zut
use std::path::Path;

use super::branch_tips_now::branch_tips_now;
use ::repo_state::{Revision, RevisionVcs, VcsError};
use ::store::registry::BranchTip;

fn refs() -> RevisionVcs {
    RevisionVcs {
        ref_value: Box::new(|name: &str| match name {
            "refs/heads/main" => Ok(Some(Revision("m1".into()))),
            "refs/heads/zone" => Ok(Some(Revision("z2".into()))),
            "refs/heads/broken" => Err(VcsError::Unavailable),
            _ => Ok(None),
        }),
        ..RevisionVcs::default()
    }
}

fn tip(branch: &str, commit: &str) -> BranchTip {
    BranchTip { branch: branch.into(), commit: commit.into() }
}

#[test]
fn branch_tips_now_reads_each_branch_ref_and_leaves_out_the_unreadable() {
    #[rustfmt::skip]
    let rows: [(&str, &[&str], Vec<BranchTip>); 5] = [
        ("no branches", &[], vec![]),
        ("one branch", &["zone"], vec![tip("zone", "z2")]),
        ("two branches, in the order asked", &["zone", "main"], vec![tip("zone", "z2"), tip("main", "m1")]),
        ("a branch with no ref is left out", &["gone", "main"], vec![tip("main", "m1")]),
        ("a branch whose ref cannot be read is left out", &["broken", "zone"], vec![tip("zone", "z2")]),
    ];
    let vcs = refs();
    for (row, branches, expected) in rows {
        let branches: Vec<String> = branches.iter().map(|branch| branch.to_string()).collect();
        assert_eq!(branch_tips_now(&vcs, Path::new("/repo"), &branches), expected, "{row}");
    }
}
