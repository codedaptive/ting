// codechi:test rit
mod integration {
    use super::super::project_common_dir::project_common_dir;
    use ::builder::registry::{register_project, RegisterOptions};
    use ::shared::test_support::TempDir;
    use std::process::Command;

    #[test]
    fn rit_project_common_dir() {
        for case in ["recorded wins over git", "git repository", "outside git"] {
            let fixture = TempDir::new("project-common-dir");
            let state = fixture.path.join("state");
            let root = fixture.path.join("root");
            std::fs::create_dir(&root).unwrap();
            if case != "outside git" {
                assert!(Command::new("git")
                    .args(["init", "--quiet"])
                    .current_dir(&root)
                    .env_remove("GIT_DIR")
                    .env_remove("GIT_WORK_TREE")
                    .status()
                    .unwrap()
                    .success(), "{case}");
            }
            let expected = match case {
                "recorded wins over git" => {
                    let opts = RegisterOptions {
                        common_dir: Some("/recorded/.git".into()),
                        ..RegisterOptions::default()
                    };
                    register_project(&state, &root, &opts).unwrap();
                    Some("/recorded/.git".to_string())
                }
                "git repository" => Some(std::fs::canonicalize(root.join(".git")).unwrap().to_string_lossy().into_owned()),
                _ => None,
            };
            assert_eq!(project_common_dir(&state, &root), expected, "{case}");
        }
    }
}
