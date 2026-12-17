// codechi:test rit
use super::{resolve_repo_anchor, session_call_guard, RepoAnchor, MISSING_PROJECT_PATH_TEXT};
use ::shared::test_repo::add_worktree;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use serde_json::{json, Map, Value};
use std::path::PathBuf;

fn args(value: Value) -> Map<String, Value> {
    value.as_object().expect("object").clone()
}

fn path_arg(p: &std::path::Path) -> Map<String, Value> {
    args(json!({ "projectPath": p.to_str().unwrap() }))
}

struct Fixture {
    tmp: TempDir,
    repo: PathBuf,
    wt: PathBuf,
    anchor: RepoAnchor,
}

fn fixture(tag: &str) -> Fixture {
    let tmp = TempDir::new(tag);
    let repo = init_repo(&tmp.join("repo"));
    std::fs::create_dir(repo.join("src/app")).unwrap();
    let wt = tmp.join("wt");
    add_worktree(&repo, &wt);
    let anchor = resolve_repo_anchor(&repo);
    Fixture {
        tmp,
        repo,
        wt,
        anchor,
    }
}

#[test]
fn a_missing_or_non_string_or_blank_project_path_gets_exactly_the_missing_argument_text() {
    let f = fixture("guard-missing");
    for value in [
        json!({}),
        json!({"projectPath": null}),
        json!({"projectPath": ""}),
        json!({"projectPath": "   \t"}),
        json!({"projectPath": 42}),
        json!({"projectPath": {"path": "x"}}),
    ] {
        assert_eq!(
            session_call_guard(&args(value.clone()), Some(&f.anchor)),
            Err(MISSING_PROJECT_PATH_TEXT.to_string()),
            "{value}"
        );
    }
}

#[test]
fn the_missing_argument_text_comes_before_the_anchor_is_consulted() {
    assert_eq!(
        session_call_guard(&Map::new(), None),
        Err(MISSING_PROJECT_PATH_TEXT.to_string())
    );
}

#[test]
fn a_session_with_no_anchor_is_told_to_restart() {
    let f = fixture("guard-noanchor");
    let text = session_call_guard(&path_arg(&f.repo), None).unwrap_err();
    assert!(text.contains("did not report the directory"), "{text}");
    assert!(text.contains("Restart the session"), "{text}");
}

#[test]
fn the_root_a_subdirectory_a_missing_path_and_a_sibling_worktree_are_inside() {
    let f = fixture("guard-inside");
    for given in [
        f.repo.clone(),
        f.repo.join("src"),
        f.repo.join("src/not-created-yet/x.ts"),
        f.wt.clone(),
        f.wt.join("src"),
    ] {
        assert_eq!(
            session_call_guard(&path_arg(&given), Some(&f.anchor)),
            Ok(given.clone())
        );
    }
    let from_wt = resolve_repo_anchor(&f.wt);
    assert_eq!(
        session_call_guard(&path_arg(&f.repo), Some(&from_wt)),
        Ok(f.repo.clone())
    );
}

#[test]
fn an_unrelated_repository_gets_guidance_naming_the_anchor() {
    let f = fixture("guard-other");
    let other = init_repo(&f.tmp.join("other"));
    let text = session_call_guard(&path_arg(&other), Some(&f.anchor)).unwrap_err();
    let root = f.anchor.root.display().to_string();
    let given = other.display().to_string();
    let expected = format!(
        "This Ting session answers only for the repository it was launched in, {root}, and its git worktrees, \
         or, launched outside git, only the launch directory and what is below it. \"{given}\" is outside it. Pass a \
         projectPath inside {root} (or one of its worktrees), and use your built-in tools (Read/Grep/Glob) for code elsewhere."
    );
    assert_eq!(text, expected);
}

#[test]
fn a_plain_directory_the_filesystem_root_and_a_nested_repository_are_outside() {
    let f = fixture("guard-outside");
    std::fs::create_dir(f.tmp.join("plain")).unwrap();
    let nested = init_repo(&f.repo.join("vendor/nested"));
    for given in [
        f.tmp.join("plain"),
        f.tmp.path.clone(),
        PathBuf::from("/"),
        nested.clone(),
        nested.join("sub-not-created"),
    ] {
        let text = session_call_guard(&path_arg(&given), Some(&f.anchor)).unwrap_err();
        assert!(
            text.contains(&f.anchor.root.display().to_string()),
            "{text}"
        );
    }
}

#[test]
fn a_relative_project_path_resolves_against_the_launch_directory() {
    let f = fixture("guard-relative");
    assert_eq!(
        session_call_guard(&args(json!({"projectPath": "src"})), Some(&f.anchor)),
        Ok(f.repo.join("src"))
    );
    assert_eq!(
        session_call_guard(&args(json!({"projectPath": "../wt"})), Some(&f.anchor)),
        Ok(f.wt.clone())
    );
    assert!(session_call_guard(&args(json!({"projectPath": "../.."})), Some(&f.anchor)).is_err());
}

#[cfg(unix)]
#[test]
fn a_link_inside_the_repository_to_another_repository_is_outside() {
    let f = fixture("guard-link");
    let other = init_repo(&f.tmp.join("other"));
    std::os::unix::fs::symlink(&other, f.repo.join("src/escape")).unwrap();
    assert!(session_call_guard(&path_arg(&f.repo.join("src/escape")), Some(&f.anchor)).is_err());
}

#[cfg(unix)]
#[test]
fn outside_git_the_launch_directory_and_below_are_inside_and_a_lookalike_sibling_is_not() {
    let tmp = TempDir::new("guard-plain");
    let launch = tmp.join("workspace");
    std::fs::create_dir_all(launch.join("svc-a")).unwrap();
    std::fs::create_dir(tmp.join("workspace-sibling")).unwrap();
    std::fs::create_dir(tmp.join("outside")).unwrap();
    std::os::unix::fs::symlink(tmp.join("outside"), launch.join("escape")).unwrap();
    let anchor = resolve_repo_anchor(&launch);
    assert_eq!(anchor.common_dir, None);
    for given in [
        launch.clone(),
        launch.join("svc-a"),
        launch.join("svc-b/not-yet"),
    ] {
        assert_eq!(
            session_call_guard(&path_arg(&given), Some(&anchor)),
            Ok(given.clone())
        );
    }
    assert_eq!(
        session_call_guard(&args(json!({"projectPath": "svc-a"})), Some(&anchor)),
        Ok(launch.join("svc-a"))
    );
    for given in [
        tmp.join("workspace-sibling"),
        tmp.path.clone(),
        launch.join("escape"),
    ] {
        let text = session_call_guard(&path_arg(&given), Some(&anchor)).unwrap_err();
        assert!(text.contains(&launch.display().to_string()), "{text}");
    }
    let text = session_call_guard(
        &args(json!({"projectPath": "../workspace-sibling"})),
        Some(&anchor),
    )
    .unwrap_err();
    assert!(
        text.contains("\"../workspace-sibling\" is outside it"),
        "{text}"
    );
}
