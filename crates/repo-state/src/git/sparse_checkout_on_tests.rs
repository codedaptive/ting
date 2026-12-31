use std::path::{Path, PathBuf};

use super::fake_vcs::FakeVcs;
use crate::{sparse_checkout_on, ConfigScope, ConfigSetting, VcsError};

#[test]
fn sparse_checkout_on_checks_index_then_config() {
    for (row, sparse, config, config_error, expected, calls) in [
        ("skip-worktree short circuits", Ok(true), None, true, Ok(true), vec!["is_sparse"]),
        ("true", Ok(false), Some("TrUe"), false, Ok(true), vec!["is_sparse", "config_origin"]),
        ("yes", Ok(false), Some("YeS"), false, Ok(true), vec!["is_sparse", "config_origin"]),
        ("on", Ok(false), Some("oN"), false, Ok(true), vec!["is_sparse", "config_origin"]),
        ("nonzero integer", Ok(false), Some("-2"), false, Ok(true), vec!["is_sparse", "config_origin"]),
        ("disabled with leftover patterns", Ok(false), Some("false"), false, Ok(false), vec!["is_sparse", "config_origin"]),
        ("plain checkout", Ok(false), None, false, Ok(false), vec!["is_sparse", "config_origin"]),
        ("index error", Err(VcsError::Failed("index".into())), None, false, Err(VcsError::Failed("index".into())), vec!["is_sparse"]),
        ("config error", Ok(false), None, true, Err(VcsError::Failed("config".into())), vec!["is_sparse", "config_origin"]),
    ] {
        let vcs = FakeVcs {
            is_sparse: Box::new(move |_| sparse.clone()),
            config_origin: Box::new(move |dir, key| {
                assert_eq!(dir, Path::new("/repo"));
                assert_eq!(key, "core.sparseCheckout");
                if config_error {
                    Err(VcsError::Failed("config".into()))
                } else {
                    Ok(config.map(|value| ConfigSetting {
                        value: value.into(),
                        scope: ConfigScope::Local,
                        origin: "/repo/.git/config".into(),
                    }))
                }
            }),
            ..Default::default()
        };
        assert_eq!(sparse_checkout_on(&vcs, Path::new("/repo")), expected, "{row}");
        assert_eq!(
            *vcs.calls.borrow(),
            calls.into_iter().map(|name| (name, PathBuf::from("/repo"))).collect::<Vec<_>>(),
            "{row}"
        );
    }
}
