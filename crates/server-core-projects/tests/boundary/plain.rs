#![cfg(unix)]
use ::shared::test_support::TempDir;
use serde_json::{json, Map, Value};
use server_core_projects::DiskRoots;
use project_roots::{resolve_repo_anchor, session_call_guard};

fn args(value: Value) -> Map<String, Value> {
    value.as_object().expect("object").clone()
}

fn path_arg(p: &std::path::Path) -> Map<String, Value> {
    args(json!({ "projectPath": p.to_str().unwrap() }))
}

#[test]
fn outside_git_the_launch_directory_and_below_are_inside_and_a_lookalike_sibling_is_not() {
    let tmp = TempDir::new("guard-plain");
    let launch = tmp.join("workspace");
    std::fs::create_dir_all(launch.join("svc-a")).unwrap();
    std::fs::create_dir(tmp.join("workspace-sibling")).unwrap();
    std::fs::create_dir(tmp.join("outside")).unwrap();
    std::os::unix::fs::symlink(tmp.join("outside"), launch.join("escape")).unwrap();
    let anchor = resolve_repo_anchor(&DiskRoots, &launch);
    assert_eq!(anchor.common_dir, None);
    for given in [launch.clone(), launch.join("svc-a"), launch.join("svc-b/not-yet")] {
        assert_eq!(session_call_guard(&DiskRoots, &path_arg(&given), Some(&anchor)), Ok(given.clone()));
    }
    assert_eq!(
        session_call_guard(&DiskRoots, &args(json!({"projectPath": "svc-a"})), Some(&anchor)),
        Ok(launch.join("svc-a"))
    );
    for given in [tmp.join("workspace-sibling"), tmp.path.clone(), launch.join("escape")] {
        let text = session_call_guard(&DiskRoots, &path_arg(&given), Some(&anchor)).unwrap_err();
        assert!(text.contains(&launch.display().to_string()), "{text}");
    }
    let text =
        session_call_guard(&DiskRoots, &args(json!({"projectPath": "../workspace-sibling"})), Some(&anchor)).unwrap_err();
    assert!(text.contains("\"../workspace-sibling\" is outside it"), "{text}");
}
