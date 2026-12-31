// codechi:test zut
//! `join_path` joins and normalizes.

use super::join_path::join_path;

#[test]
fn joins_a_directory_and_a_relative_path() {
    assert_eq!(join_path("apps/web", "./src/x.ts"), "apps/web/src/x.ts");
    assert_eq!(join_path("apps/web", "../shared/x.ts"), "apps/shared/x.ts");
    assert_eq!(join_path("", "src"), "src");
    assert_eq!(join_path("a", "../../b"), "../b");
}
