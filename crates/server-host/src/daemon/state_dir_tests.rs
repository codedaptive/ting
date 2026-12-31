// codechi:test rit
use super::state_dir;
use std::path::Path;

#[test]
fn zut_missing_home_and_no_usable_xdg_reports_the_default_path() {
    for xdg in [None, Some(""), Some("rel/x")] {
        assert_eq!(state_dir(None, xdg, None), Err("Cannot find the home directory for ~/.local/state/ccting; set CCTING_STATE_DIR.".to_string()));
    }
}

#[test]
fn zut_a_relative_value_is_refused_never_resolved() {
    assert_eq!(
        state_dir(Some("rel/dir"), None, Some(Path::new("/home/u"))),
        Err("CCTING_STATE_DIR must be an absolute path (it is \"rel/dir\"); set it to an absolute path, or unset it to use $XDG_STATE_HOME/ccting or ~/.local/state/ccting.".to_string())
    );
}

mod integration {
    use super::super::state_dir;
    use ::shared::test_repo::TempDir;

    #[test]
    fn zit_the_variable_names_the_state_dir_canonically_even_before_it_exists() {
        let tmp = TempDir::new("state-dir");
        let raw = format!("{}/x/../state/", tmp.path.display());
        assert_eq!(state_dir(Some(&raw), Some("/xdg"), None), Ok(tmp.join("state")));
    }

    #[test]
    fn zit_unset_or_empty_is_ccting_state_under_home() {
        let tmp = TempDir::new("state-home");
        let want = Ok(tmp.join(".local/state/ccting"));
        assert_eq!(state_dir(None, None, Some(&tmp.path)), want);
        assert_eq!(state_dir(Some(""), None, Some(&tmp.path)), want);
    }

    #[test]
    fn zit_absolute_xdg_is_used_even_without_home_and_canonicalized() {
        let tmp = TempDir::new("state-xdg");
        let xdg = format!("{}/missing/../state", tmp.path.display());
        assert_eq!(state_dir(None, Some(&xdg), None), Ok(tmp.join("state/ccting")));
    }

    #[test]
    fn zit_relative_and_empty_xdg_fall_back_to_home() {
        let tmp = TempDir::new("state-xdg-fallback");
        for xdg in [Some(""), Some("rel/x")] {
            assert_eq!(state_dir(None, xdg, Some(&tmp.path)), Ok(tmp.join(".local/state/ccting")));
        }
    }
}
