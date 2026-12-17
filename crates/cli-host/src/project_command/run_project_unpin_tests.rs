// codechi:test rit
mod integration {
    use super::super::run_project_unpin::run_project_unpin;
    use ::builder::registry::{list_registered_projects, pin_project, registered_project_of};
    use ::cli_support::ASCII_GLYPHS;
    use ::shared::test_support::TempDir;
    use std::path::Path;
    use tool_support::project::test_project::TestProject;

    fn unpin(state: &TempDir, cwd: &Path, path: &str) -> (i32, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = run_project_unpin(&state.path, cwd, path, &ASCII_GLYPHS, &mut out, &mut err);
        (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn rit_an_unregistered_path_is_an_info_line() {
        let state = TempDir::new("project-unpin-none");
        let expected = format!("[i] {}/nowhere is not registered - nothing to do\n", state.path.display());
        assert_eq!(unpin(&state, &state.path, "nowhere"), (0, expected, String::new()));
        assert!(list_registered_projects(&state.path).is_empty());
    }

    #[test]
    fn rit_a_path_inside_an_index_unpins_the_index_root_and_keeps_it_registered() {
        let state = TempDir::new("project-unpin-state");
        let project = TestProject::with_rows("project-unpin-root", &[], &[], &[], false);
        pin_project(&state.path, project.root()).unwrap();
        let root = project.root().display().to_string();
        assert_eq!(unpin(&state, project.root(), "src"), (0, format!("[OK] Unpinned {root}\n"), String::new()));
        let listed = list_registered_projects(&state.path);
        assert_eq!(listed.len(), 1);
        assert_eq!((listed[0].root.as_str(), listed[0].flags & 1), (root.as_str(), 0));
    }

    #[test]
    fn rit_falls_back_to_the_path_as_given_when_the_index_root_has_no_record() {
        let state = TempDir::new("project-unpin-fallback-state");
        let project = TestProject::with_rows("project-unpin-fallback", &[], &[], &[], false);
        let sub = project.root().join("sub");
        std::fs::create_dir(&sub).unwrap();
        pin_project(&state.path, &sub).unwrap();
        let expected = format!("[OK] Unpinned {}\n", sub.display());
        assert_eq!(unpin(&state, project.root(), "sub"), (0, expected, String::new()));
        assert_eq!(registered_project_of(&state.path, &sub).unwrap().flags & 1, 0);
        assert!(registered_project_of(&state.path, project.root()).is_none());
    }
}
