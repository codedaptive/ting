// codechi:test zit
use super::test_project::TestProject;
#[test] fn the_open_project_reuses_its_search_name_snapshot() {let d=TestProject::new("project-name-snapshot",&[],false);let p=d.open();assert!(p.project_name_tokens().is_some_and(|names|!names.is_empty()));}
