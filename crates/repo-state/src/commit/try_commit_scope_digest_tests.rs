// codechi:test zut
use std::path::Path;

use super::revision_vcs::RevisionVcs;
use super::try_commit_scope_digest;
use crate::{Revision, VcsError};

#[test]
fn try_commit_scope_digest_distinguishes_read_failures_from_absence() {
    let rows = [
        ("absent files", None, false, false, Some("60463a00081b69a54b78a838c9be278421f18528e15545d3b341cbe1fe5b66bc")),
        ("empty ignore file", None, false, true, Some("17419642829b18baa611a6aa8d8c5a5bda18a6a3e0abe2118b43a37f6ea03294")),
        ("config read failed", Some("ccting.json"), false, false, None),
        ("ignore read failed", Some(".gitignore"), false, false, None),
        ("rule listing failed", None, true, false, None),
    ];
    for (row, failed_file, failed_rules, empty_ignore, expected) in rows {
        let vcs = RevisionVcs {
            file_bytes_at_revision: Box::new(move |_, path| {
                if failed_file == Some(path) {
                    Err(VcsError::Unavailable)
                } else if empty_ignore && path == ".gitignore" {
                    Ok(Some(vec![]))
                } else {
                    Ok(None)
                }
            }),
            ignore_rule_files: Box::new(move |_| {
                if failed_rules { Err(VcsError::Unavailable) } else { Ok(vec![]) }
            }),
            ..RevisionVcs::default()
        };
        let result = try_commit_scope_digest(&vcs, Path::new("/repo"), &Revision("c1".into()));
        match expected {
            Some(digest) => assert_eq!(result.unwrap(), digest, "{row}"),
            None => assert!(matches!(result, Err(VcsError::Unavailable)), "{row}"),
        }
    }
}
