// codechi:test rit
use super::frontload_plan::FrontloadPlan;
use super::frontload_probes::FrontloadProbes;
use super::plan_frontload::plan_frontload;
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Default)]
struct FakeProbes {
    initialized: HashSet<PathBuf>,
    workspaces: HashSet<PathBuf>,
    subs: Vec<PathBuf>,
    calls: RefCell<Vec<(&'static str, PathBuf)>>,
}

impl FrontloadProbes for FakeProbes {
    fn is_initialized(&self, dir: &Path) -> bool {
        self.calls.borrow_mut().push(("initialized", dir.to_path_buf()));
        self.initialized.contains(dir)
    }

    fn looks_like_project_root(&self, dir: &Path) -> bool {
        self.calls.borrow_mut().push(("workspace", dir.to_path_buf()));
        self.workspaces.contains(dir)
    }

    fn find_indexed_subproject_roots(&self, root: &Path) -> Vec<PathBuf> {
        self.calls.borrow_mut().push(("scan", root.to_path_buf()));
        self.subs.clone()
    }
}

fn paths(values: &[&str]) -> Vec<PathBuf> {
    values.iter().map(PathBuf::from).collect()
}

fn fake(initialized: &[&str], workspaces: &[&str], subs: &[&str]) -> FakeProbes {
    FakeProbes {
        initialized: paths(initialized).into_iter().collect(),
        workspaces: paths(workspaces).into_iter().collect(),
        subs: paths(subs),
        ..FakeProbes::default()
    }
}

fn expected(root: Option<&str>, nudges: &[&str], via_sub_scan: bool) -> FrontloadPlan {
    FrontloadPlan {
        explore_root: root.map(PathBuf::from),
        nudge_projects: paths(nudges),
        via_sub_scan,
    }
}

#[test]
fn zut_indexed_cwd_is_frontloaded_without_a_scan() {
    let probes = fake(&["/workspace"], &["/workspace"], &["/workspace/packages/api"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "how does login work", &probes),
        expected(Some("/workspace"), &[], false));
    assert_eq!(*probes.calls.borrow(), vec![("initialized", PathBuf::from("/workspace"))]);
}

#[test]
fn zut_nested_cwd_finds_nearest_indexed_ancestor() {
    let probes = fake(&["/workspace", "/workspace/src"], &[], &[]);
    assert_eq!(plan_frontload(Path::new("/workspace/src/deep"), "trace the flow", &probes),
        expected(Some("/workspace/src"), &[], false));
}

#[test]
fn zut_single_indexed_subproject_is_frontloaded() {
    let probes = fake(&[], &["/workspace"], &["/workspace/packages/api"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "how does the request get handled", &probes),
        expected(Some("/workspace/packages/api"), &[], true));
}

#[test]
fn zut_relative_path_mention_frontloads_match_and_nudges_other() {
    let probes = fake(&[], &["/workspace"], &["/workspace/packages/api", "/workspace/packages/web"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "in packages/api, how does the handler validate the token?", &probes),
        expected(Some("/workspace/packages/api"), &["/workspace/packages/web"], true));
}

#[test]
fn zut_package_name_mention_frontloads_match_and_nudges_other() {
    let probes = fake(&[], &["/workspace"], &["/workspace/packages/api", "/workspace/packages/web"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "how does the web frontend render the dashboard?", &probes),
        expected(Some("/workspace/packages/web"), &["/workspace/packages/api"], true));
}

#[test]
fn zut_no_match_nudges_all_subprojects_in_scan_order() {
    let probes = fake(&[], &["/workspace"], &["/workspace/packages/api", "/workspace/packages/web"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "how does authentication work end to end?", &probes),
        expected(None, &["/workspace/packages/api", "/workspace/packages/web"], true));
}

#[test]
fn zut_non_workspace_returns_none_without_scanning() {
    let probes = fake(&[], &[], &["/workspace/some/project"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "how does it work", &probes), expected(None, &[], false));
    let calls = probes.calls.borrow();
    assert_eq!(calls.last(), Some(&("workspace", PathBuf::from("/workspace"))));
    assert!(!calls.iter().any(|(kind, _)| *kind == "scan"));
}

#[test]
fn zut_workspace_without_indexed_subprojects_returns_none() {
    let probes = fake(&[], &["/workspace"], &[]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "how does it work", &probes), expected(None, &[], false));
    let calls = probes.calls.borrow();
    let last = &calls[calls.len() - 2..];
    assert_eq!(last, [("workspace", PathBuf::from("/workspace")), ("scan", PathBuf::from("/workspace"))]);
}

#[test]
fn zut_upwalk_includes_fifth_ancestor() {
    let probes = fake(&["/a/b"], &[], &[]);
    assert_eq!(plan_frontload(Path::new("/a/b/c/d/e/f/g"), "", &probes), expected(Some("/a/b"), &[], false));
}

#[test]
fn zut_upwalk_does_not_check_sixth_ancestor() {
    let probes = fake(&["/a"], &[], &[]);
    assert_eq!(plan_frontload(Path::new("/a/b/c/d/e/f/g"), "", &probes), expected(None, &[], false));
    let checked: Vec<PathBuf> = probes.calls.borrow().iter()
        .filter(|(kind, _)| *kind == "initialized")
        .map(|(_, path)| path.clone()).collect();
    assert_eq!(checked, paths(&["/a/b/c/d/e/f/g", "/a/b/c/d/e/f", "/a/b/c/d/e", "/a/b/c/d", "/a/b/c", "/a/b"]));
}

#[test]
fn zut_equal_score_prefers_shorter_relative_path() {
    let probes = fake(&[], &["/workspace"], &["/workspace/packages/long/api", "/workspace/p/api"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "change the api", &probes),
        expected(Some("/workspace/p/api"), &["/workspace/packages/long/api"], true));
}

#[test]
fn zut_equal_score_and_length_preserve_first_scanned() {
    let probes = fake(&[], &["/workspace"], &["/workspace/a/api", "/workspace/b/api"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "change the api", &probes),
        expected(Some("/workspace/a/api"), &["/workspace/b/api"], true));
}

#[test]
fn zut_path_score_beats_name_score_even_when_path_is_longer() {
    let probes = fake(&[], &["/workspace"], &["/workspace/packages/web", "/workspace/packages/long/api"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "web and packages/long/api", &probes),
        expected(Some("/workspace/packages/long/api"), &["/workspace/packages/web"], true));
}

#[test]
fn zut_name_shorter_than_three_utf16_units_does_not_score() {
    let probes = fake(&[], &["/workspace"], &["/workspace/packages/ui", "/workspace/packages/api"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "change ui", &probes),
        expected(None, &["/workspace/packages/ui", "/workspace/packages/api"], true));
}

#[test]
fn zut_name_match_requires_ascii_word_boundaries() {
    let probes = fake(&[], &["/workspace"], &["/workspace/packages/api", "/workspace/packages/web"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "change apis", &probes),
        expected(None, &["/workspace/packages/api", "/workspace/packages/web"], true));
}

#[test]
fn zut_path_and_name_matching_are_case_insensitive() {
    let probes = fake(&[], &["/workspace"], &["/workspace/Packages/API", "/workspace/Packages/Web"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "in PACKAGES/api", &probes),
        expected(Some("/workspace/Packages/API"), &["/workspace/Packages/Web"], true));
}

#[test]
fn zut_relative_cwd_is_made_absolute_and_normalized_lexically() {
    let base = std::env::current_dir().unwrap().join("frontload-relative");
    let probes = FakeProbes { initialized: [base.clone()].into_iter().collect(), ..FakeProbes::default() };
    assert_eq!(plan_frontload(Path::new("frontload-relative/./child/.."), "", &probes), FrontloadPlan {
        explore_root: Some(base), nudge_projects: vec![], via_sub_scan: false,
    });
}
