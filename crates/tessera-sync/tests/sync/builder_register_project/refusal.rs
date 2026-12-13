use super::*;

pub(super) fn refused_base_cases(cases: &mut crate::Cases) {
    use crate::support::{git, temp_tree, write};
    for (name, scenario, token) in [
        ("self_base", "self", "itself"),
        ("missing_base", "missing", "does not exist"),
        ("another_repo", "other", "not a working copy"),
        ("looping_base", "loop", "lead back"),
        ("damaged_base", "damaged", "cannot be read"),
    ] {
        cases.check(name, move || {
            let tree = temp_tree("register-over-refusal");
            let state = tree.root.join("state");
            let main = tree.root.join("main");
            std::fs::create_dir_all(&main).unwrap();
            git(&main, &["init", "-q"]);
            write(&main, "a.rs", "fn a() {}\n");
            git(&main, &["add", "."]);
            git(&main, &["commit", "-q", "-m", "one"]);
            let main = std::fs::canonicalize(main).unwrap();
            let vcs = ::repo_state_git::GitVcs::default();
            let mut previous_layer = None;
            let base = match scenario {
                "self" => main.clone(),
                "missing" => std::fs::canonicalize(&tree.root).unwrap().join("gone"),
                "other" => {
                    let other = tree.root.join("other");
                    std::fs::create_dir_all(&other).unwrap();
                    git(&other, &["init", "-q"]);
                    write(&other, "b.rs", "fn b() {}\n");
                    git(&other, &["add", "."]);
                    git(&other, &["commit", "-q", "-m", "one"]);
                    std::fs::canonicalize(other).unwrap()
                }
                "loop" | "damaged" => {
                    git(&main, &["worktree", "add", "-q", "--detach", "../wt", "HEAD"]);
                    let wt = std::fs::canonicalize(tree.root.join("wt")).unwrap();
                    let file = layer_path(&state, wt.to_str().unwrap());
                    if scenario == "loop" {
                        let opts = RegisterOptions {
                            base: Some(main.to_str().unwrap().into()),
                            kind: Some(ProjectKind::Overlay),
                            ..RegisterOptions::default()
                        };
                        ::builder_registry::register_project_over(&state, &wt, &opts, &vcs).unwrap();
                    } else {
                        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                        std::fs::write(&file, "not json").unwrap();
                    }
                    previous_layer = Some((file.clone(), std::fs::read(file).unwrap()));
                    wt
                }
                _ => unreachable!(),
            };
            let base = base.to_str().unwrap();
            let opts = RegisterOptions {
                base: Some(base.into()),
                kind: Some(ProjectKind::Overlay),
                ..RegisterOptions::default()
            };
            let error = ::builder_registry::register_project_over(&state, &main, &opts, &vcs).unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
            let message = error.to_string();
            assert!(message.contains(token), "{message}");
            assert!(message.contains(base), "{message}");
            assert!(!message.contains("unregister"), "{message}");
            assert!(!record_path(&state, main.to_str().unwrap()).exists());
            assert!(!layer_path(&state, main.to_str().unwrap()).exists());
            if let Some((file, before)) = previous_layer {
                assert_eq!(std::fs::read(file).unwrap(), before);
            }
        });
    }
}
