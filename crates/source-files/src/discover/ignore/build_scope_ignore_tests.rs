// codechi:test zit
use std::fs;

use crate::discover::build_scope_ignore;
use crate::discover::ScanConfig;

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn prunes_folders_ignored_only_by_a_nested_gitignore() {
        let root = std::env::temp_dir().join(format!("tessera-scope-{}", std::process::id()));
        fs::create_dir_all(root.join("pkg/build")).unwrap();
        fs::write(root.join("pkg/app.ts"), "x").unwrap();
        fs::write(root.join("pkg/build/out.ts"), "x").unwrap();
        fs::write(root.join("pkg/.gitignore"), "build/\n").unwrap();
        shared::test_repo::git(&root, &["init", "-q"]);
        let scope = build_scope_ignore(&root, &ScanConfig::default(), None);
        assert!(!scope.ignores("pkg/app.ts"));
        assert!(scope.ignores("pkg/build/"));
        assert!(scope.ignores("pkg/build/out.ts"));
        fs::remove_dir_all(&root).unwrap();
    }
}
