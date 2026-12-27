// codechi:test zit
use std::fs;

use crate::discover::build_default_ignore;

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn survives_a_bad_gitignore_and_applies_its_valid_rules() {
        let root = std::env::temp_dir().join(format!("tessera-default-ignore-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(".gitignore"), "dist/\n\\\\[\n!vendor/\n").unwrap();
        let ig = build_default_ignore(&root);
        assert!(ig.ignores("dist/"));
        assert!(!ig.ignores("src/app.ts"));
        assert!(!ig.ignores("vendor/lib.go"));
        assert!(ig.ignores("node_modules/x.js"));
        fs::remove_dir_all(&root).unwrap();
    }
}
