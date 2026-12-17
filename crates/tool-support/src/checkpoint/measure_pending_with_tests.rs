// codechi:test rit
use std::path::PathBuf;

use super::measure_pending_with::measure_pending_with;
use crate::project::test_project::TestProject;
use ::repo_state::PendingChangeCounts;
use ::store::location::database_path;
use ::store::StoreError;

// Every test opens a real project on disk (TestProject), so all are in the integration group.
mod integration {
    use super::*;

    #[test]
    fn rit_the_measurement_gets_the_projects_root_and_store() {
        let project = TestProject::new("pending-with-inputs", &[], false);
        let mut seen: Option<(PathBuf, PathBuf)> = None;
        measure_pending_with(&project.open(), |root, store, _| {
            seen = Some((root.to_path_buf(), store.path().to_path_buf()));
            Ok(PendingChangeCounts::default())
        });
        assert_eq!(seen, Some((project.root().to_path_buf(), database_path(project.root()))));
    }

    #[test]
    fn rit_pending_sums_added_modified_and_removed() {
        // 4 + 1 + 2 = 7; every proper subset of the kinds sums to something else (4, 1, 2, 5, 6, 3).
        let project = TestProject::new("pending-with-sum", &[], false);
        let counts = PendingChangeCounts { added: 4, modified: 1, removed: 2 };
        assert_eq!(measure_pending_with(&project.open(), |_, _, _| Ok(counts)), Some(7));
    }

    #[test]
    fn rit_a_failed_measurement_is_unknown() {
        let project = TestProject::new("pending-with-err", &[], false);
        assert_eq!(measure_pending_with(&project.open(), |_, _, _| Err(StoreError::ReadOnly)), None);
    }

    #[test]
    fn rit_pending_respects_project_excludes() {
        let project = TestProject::new("pending-excluded", &[], false);
        std::fs::write(project.root().join(::source_files::PROJECT_CONFIG_FILENAME), r#"{"exclude": ["private_gen/**"]}"#)
            .unwrap();
        std::fs::create_dir_all(project.root().join("private_gen")).unwrap();
        std::fs::write(project.root().join("private_gen/b.rs"), "fn b() {}\n").unwrap();

        assert_eq!(crate::checkpoint::measure_pending(&project.open()), Some(0));
    }
}
