// codechi:test rit
use super::select_index_root_for_call;
use super::select_index_root_for_call_fenced;
use super::select_index_root_for_call_tests::marker;
use super::FencedSelection;
use ::shared::test_repo::{init_repo, TempDir};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

type Row = (&'static str, &'static [&'static str], &'static [&'static str], &'static [&'static str], &'static str, bool, Result<Option<&'static str>, &'static str>, &'static [&'static str]);

#[test]
fn select_index_root_for_call_fenced_stops_at_a_fence_and_skips_one_inside_the_repo() {
    let rows: [Row; 10] = [
        ("a fenced ancestor with no index between", &[], &["outer"], &[], "outer/a/b", false, Err("outer"), &[]),
        ("an own index under a fenced outer", &[], &["outer"], &["outer/inner"], "outer/inner/src", false, Ok(Some("outer/inner")), &["outer"]),
        ("a fenced outer holding an index", &[], &["outer"], &["outer"], "outer/a", false, Err("outer"), &[]),
        ("a fenced git root with no index", &["repo"], &["repo"], &[], "repo/src/x", false, Err("repo"), &[]),
        ("a fenced git root holding an index", &["repo"], &["repo"], &["repo"], "repo/src/x", false, Err("repo"), &[]),
        ("a fenced subproject inside the repo", &["repo"], &["repo/src"], &["repo", "repo/src"], "repo/src/x", false, Ok(Some("repo")), &[]),
        ("a builder, a repo inside a fenced indexed outer", &["outer/inner"], &["outer"], &["outer"], "outer/inner/src", true, Err("outer"), &[]),
        ("no fence, an index", &[], &[], &["plain"], "plain/src/missing", false, Ok(Some("plain")), &[]),
        ("no fence, no index", &[], &[], &[], "plain/src", false, Ok(None), &[]),
        ("no fence, a builder and a foreign nested repo", &["outer", "outer/inner"], &[], &["outer"], "outer/inner/src", true, Ok(None), &[]),
    ];
    for (row, repos, fences, indexes, call, has_builder, selected, never_asked) in rows {
        let tmp = TempDir::new("select-fenced");
        for repo in repos {
            init_repo(&tmp.join(repo));
        }
        std::fs::create_dir_all(tmp.join(call)).unwrap();
        for index in indexes {
            marker(&tmp.join(index));
        }
        let fences: Vec<PathBuf> = fences.iter().map(|fence| tmp.join(fence)).collect();
        let asked = RefCell::new(Vec::new());
        let fenced = |dir: &Path| {
            asked.borrow_mut().push(dir.to_path_buf());
            fences.iter().any(|fence| fence == dir)
        };
        let expected = match selected {
            Err(stop) => FencedSelection::Fenced(tmp.join(stop)),
            Ok(root) => FencedSelection::Selected(root.map(|root| tmp.join(root))),
        };
        assert_eq!(select_index_root_for_call_fenced(&tmp.join(call), has_builder, &fenced), expected, "{row}");
        for outer in never_asked {
            assert!(!asked.borrow().contains(&tmp.join(outer)), "{row}");
        }
        if fences.is_empty() {
            assert_eq!(
                FencedSelection::Selected(select_index_root_for_call(&tmp.join(call), has_builder)),
                expected,
                "{row}"
            );
        }
    }
}
