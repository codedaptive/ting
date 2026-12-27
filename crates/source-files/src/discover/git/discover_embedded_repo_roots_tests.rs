// codechi:test zit
use std::fs;

use crate::discover::discover_embedded_repo_roots;
use crate::discover::ScanConfig;

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn finds_untracked_clones_and_opted_in_ignored_ones() {
        let root = std::env::temp_dir().join(format!("tessera-discover-roots-{}", std::process::id()));
        for repo in ["vendor-src/lib", "packages/proj-a", "scratch/junk"] {
            fs::create_dir_all(root.join(repo)).unwrap();
            fs::write(root.join(repo).join("a.ts"), "x").unwrap();
            shared::test_repo::git(&root.join(repo), &["init", "-q"]);
        }
        fs::write(root.join(".gitignore"), "/packages/\n/scratch/\n").unwrap();
        shared::test_repo::git(&root, &["init", "-q"]);
        let config = ScanConfig { include_ignored: vec!["packages/".into()], ..Default::default() };
        let mut roots = discover_embedded_repo_roots(&root, &config);
        roots.sort();
        assert_eq!(roots, ["packages/proj-a/", "vendor-src/lib/"]);
        assert_eq!(discover_embedded_repo_roots(&root, &ScanConfig::default()), ["vendor-src/lib/"]);
        fs::remove_dir_all(&root).unwrap();
    }
}
