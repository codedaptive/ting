// codechi:test zit
use std::collections::HashMap;
use std::fs;

use crate::discover::scan_directory;
use crate::discover::ScanConfig;
use ::shared::Language;

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn keeps_source_files_and_counts_override_extensions() {
        let root = std::env::temp_dir().join(format!("tessera-scan-{}", std::process::id()));
        for rel in ["src/a.ts", "notes.txt", "lib/x.jsm"] {
            fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
            fs::write(root.join(rel), "x").unwrap();
        }
        shared::test_repo::git(&root, &["init", "-q"]);
        let mut plain = scan_directory(&root, &ScanConfig::default());
        plain.sort();
        assert_eq!(plain, ["src/a.ts"]);
        let overrides: HashMap<String, Language> = [(".jsm".to_string(), Language::Javascript)].into();
        let mut with = scan_directory(&root, &ScanConfig { overrides, ..Default::default() });
        with.sort();
        assert_eq!(with, ["lib/x.jsm", "src/a.ts"]);
        fs::remove_dir_all(&root).unwrap();
    }
}
