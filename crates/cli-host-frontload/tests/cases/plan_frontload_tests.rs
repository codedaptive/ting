use cli_host_frontload::FrontloadPlan;
use cli_host_frontload::FrontloadProbes;
use cli_host_frontload::plan_frontload;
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
fn zut_package_name_mention_frontloads_match_and_nudges_other() {
    let probes = fake(&[], &["/workspace"], &["/workspace/packages/api", "/workspace/packages/web"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "how does the web frontend render the dashboard?", &probes),
        expected(Some("/workspace/packages/web"), &["/workspace/packages/api"], true));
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
fn ancestor_lookup_stops_after_the_fifth_parent() {
    let probes = fake(&["/a/b"], &[], &[]);
    assert_eq!(plan_frontload(Path::new("/a/b/c/d/e/f/g"), "", &probes), expected(Some("/a/b"), &[], false));
    let probes = fake(&["/a"], &[], &[]);
    assert_eq!(plan_frontload(Path::new("/a/b/c/d/e/f/g"), "", &probes), expected(None, &[], false));
    let checked: Vec<PathBuf> = probes.calls.borrow().iter()
        .filter(|(kind, _)| *kind == "initialized")
        .map(|(_, path)| path.clone()).collect();
    assert_eq!(checked, paths(&["/a/b/c/d/e/f/g", "/a/b/c/d/e/f", "/a/b/c/d/e", "/a/b/c/d", "/a/b/c", "/a/b"]));
}

#[test]
fn tied_candidates_prefer_shorter_paths_then_scan_order() {
    let probes = fake(&[], &["/workspace"], &["/workspace/packages/long/api", "/workspace/p/api"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "change the api", &probes),
        expected(Some("/workspace/p/api"), &["/workspace/packages/long/api"], true));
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
fn names_must_be_whole_words_of_at_least_three_utf16_units() {
    let probes = fake(&[], &["/workspace"], &["/workspace/packages/ui", "/workspace/packages/api"]);
    assert_eq!(plan_frontload(Path::new("/workspace"), "change ui", &probes),
        expected(None, &["/workspace/packages/ui", "/workspace/packages/api"], true));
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
