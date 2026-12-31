// codechi:test zit
//! Only `file:` dependencies of an oh-package.json5 are members.

use super::read_ohpm_file_deps::read_ohpm_file_deps;
use crate::test_support::disk_context;

#[test]
fn file_dependencies_are_read_registry_ones_are_not() {
    let text = r#"{ // json5 comments and trailing commas
        "dependencies": {"data": "file:../../core/data", "@ohos/axios": "^2.0.0", "blank": "file: ",},
    }"#;
    let ctx = disk_context(&[("m/oh-package.json5", text.into())]);
    assert_eq!(
        read_ohpm_file_deps(&ctx, "m/oh-package.json5"),
        [("data".to_string(), "../../core/data".to_string())]
    );
    assert!(read_ohpm_file_deps(&ctx, "missing/oh-package.json5").is_empty());
}
