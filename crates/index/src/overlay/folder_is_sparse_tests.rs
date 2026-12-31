// codechi:test rit
use std::path::Path;

use super::folder_is_sparse::folder_is_sparse;
use super::folder_sparseness::FolderSparseness;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::{ConfigScope, ConfigSetting, VcsError};

#[test]
fn folder_is_sparse_maps_each_answer_to_its_sparseness() {
    let rows: [(&str, fn() -> Result<bool, VcsError>, Option<&str>, bool, FolderSparseness, &[&str]); 8] = [
        ("plain checkout is whole", || Ok(false), None, false, FolderSparseness::Whole, &["is_sparse", "config_origin"]),
        ("disabled with leftover patterns is whole", || Ok(false), Some("false"), false, FolderSparseness::Whole, &["is_sparse", "config_origin"]),
        ("covering checkout is sparse", || Ok(false), Some("true"), false, FolderSparseness::Sparse, &["is_sparse", "config_origin"]),
        ("no working copy is whole", || Err(VcsError::NotAWorkingCopy), None, false, FolderSparseness::Whole, &["is_sparse"]),
        ("sparse is sparse", || Ok(true), None, true, FolderSparseness::Sparse, &["is_sparse"]),
        ("git failed is unknown", || Err(VcsError::Failed("git failed".into())), None, false, FolderSparseness::Unknown, &["is_sparse"]),
        ("unavailable is unknown", || Err(VcsError::Unavailable), None, false, FolderSparseness::Unknown, &["is_sparse"]),
        ("config failed is unknown", || Ok(false), None, true, FolderSparseness::Unknown, &["is_sparse", "config_origin"]),
    ];
    for (row, answer, config, config_error, expected, calls) in rows {
        let vcs = FakeVcs {
            is_sparse: Box::new(move |_| answer()),
            config_origin: Box::new(move |_, _| {
                if config_error {
                    Err(VcsError::Unavailable)
                } else {
                    Ok(config.map(|value| ConfigSetting {
                        value: value.into(),
                        scope: ConfigScope::Local,
                        origin: "/repo/.git/config".into(),
                    }))
                }
            }),
            ..FakeVcs::default()
        };
        assert_eq!(folder_is_sparse(&vcs, Path::new("/layer")), expected, "{row}");
        assert_eq!(
            *vcs.calls.borrow(),
            calls.iter().map(|name| (*name, Path::new("/layer").to_path_buf())).collect::<Vec<_>>(),
            "{row}"
        );
    }
}
