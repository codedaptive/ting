// codechi:test zut
use super::layer_path_after::layer_path_after;
use ::repo_state::fake_vcs::FakeVcs;
use ::repo_state::{temp_dir, Revision, SparseNotRead, VcsError};

#[test]
fn only_left_out_paths_are_read_from_head() {
    let folder = temp_dir("layer-path-after");
    std::fs::write(folder.join("held.rs"), "disk").unwrap();
    for (path, holds, top_fails, revision_fails, expected, calls) in [
        ("held.rs", Some(true), false, false, Ok(Some("disk")), 0),
        ("sparse.rs", Some(false), false, false, Ok(Some("head")), 1),
        ("gone.rs", Some(false), false, false, Ok(None), 1),
        ("sparse.rs", Some(false), true, false, Err(SparseNotRead), 0),
        ("held.rs", None, false, false, Err(SparseNotRead), 0),
        ("sparse.rs", Some(false), false, true, Err(SparseNotRead), 1),
    ] {
        let top = folder.to_path_buf();
        let vcs = FakeVcs {
            working_copy_root: Box::new(move |_| {
                if top_fails { Err(VcsError::Failed("denied".into())) } else { Ok(top.clone()) }
            }),
            file_at_revision: Box::new(move |_, revision, requested| {
                assert_eq!(revision.0, "h2");
                assert_eq!(requested, path);
                if revision_fails {
                    Err(VcsError::Failed("revision read failed".into()))
                } else {
                    Ok((requested == "sparse.rs").then(|| "head".into()))
                }
            }),
            ..FakeVcs::default()
        };
        let actual = layer_path_after(&vcs, &folder, &Revision("h2".into()), path, holds);
        let case = format!("{path}, holds: {holds:?}, top fails: {top_fails}, revision fails: {revision_fails}");
        assert_eq!(actual, expected.map(|text| text.map(String::from)), "{case}");
        if holds.is_none() {
            assert!(vcs.calls.borrow().is_empty(), "{case}");
        }
        assert_eq!(
            vcs.calls.borrow().iter().filter(|(name, _)| *name == "file_at_revision").cloned().collect::<Vec<_>>(),
            vec![("file_at_revision", folder.to_path_buf()); calls],
            "{case}"
        );
    }
}
