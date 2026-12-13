use repo_state_freshness::ChangesSinceIndexOptions;
use std::process::Command;

#[test]
fn default_scan_skips_the_environment_folder() {
    // Keep the injected environment local to this case.
    if std::env::var("CCTING_DIR").as_deref() != Ok(".side-index") {
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "default_scan_skips_the_environment_folder"])
            .env("CCTING_DIR", ".side-index")
            .output().unwrap();
        let report = String::from_utf8_lossy(&child.stdout);
        assert!(child.status.success() && report.contains("1 passed"), "{report}");
        return;
    }
    assert_eq!(ChangesSinceIndexOptions::default().scan.index_folder, ".side-index");
}
