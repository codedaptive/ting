// codechi:test rit
use super::admit::Admit;
use super::select_index_root_probed::select_index_root_probed;
use ::shared::git::default_vcs;
use ::shared::test_repo::{init_repo, TempDir};
use std::cell::RefCell;
use std::path::Path;

#[test]
fn select_index_root_probed_asks_its_probe_in_both_walks_and_ends_at_a_stop() {
    let tmp = TempDir::new("select-probed");
    let repo = init_repo(&tmp.join("repo"));
    let sub = repo.join("src");
    for (row, has_builder, stop, expected, asked) in [
        ("an index inside the git root moves to the re-walk", false, None, Ok(Some(tmp.path.clone())), vec![sub.join("deep"), sub.clone(), repo.clone(), tmp.path.clone()]),
        ("a stop in the re-walk ends selection there", true, Some(repo.clone()), Err(repo.clone()), vec![sub.join("deep"), sub.clone(), repo.clone()]),
        ("a stop in the first walk ends selection before the re-walk", true, Some(sub.join("deep")), Err(sub.join("deep")), vec![sub.join("deep")]),
    ] {
        let seen = RefCell::new(Vec::new());
        let admits = |dir: &Path| {
            seen.borrow_mut().push(dir.to_path_buf());
            if stop.as_deref() == Some(dir) {
                Admit::Stop
            } else if dir == sub || dir == tmp.path {
                Admit::Index
            } else {
                Admit::Skip
            }
        };
        assert_eq!(
            select_index_root_probed(&default_vcs(), &sub.join("deep"), has_builder, &admits),
            expected,
            "{row}"
        );
        assert_eq!(seen.into_inner(), asked, "{row}");
    }
}
