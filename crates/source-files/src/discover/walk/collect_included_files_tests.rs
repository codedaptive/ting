// codechi:test zit
use std::fs;

use crate::collect_included_files;
use crate::discover::ScanConfig;

#[test]
#[ignore = "real temp dir"]
fn walks_the_included_folders_and_honours_exclude_and_the_defaults() {
    let root = std::env::temp_dir().join(format!("tessera-included-{}", std::process::id()));
    for (rel, body) in [
        ("Tools/a.ts", "x"),
        ("Tools/deep/b.ts", "x"),
        ("Tools/node_modules/c.ts", "x"),
        ("Tools/excluded/d.ts", "x"),
        ("Tools/notes.txt", "x"),
        ("Other/e.ts", "x"),
    ] {
        fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
        fs::write(root.join(rel), body).unwrap();
    }
    let config = ScanConfig {
        include: vec!["Tools/".into()],
        exclude: vec!["Tools/excluded/".into()],
        ..Default::default()
    };
    let mut files = collect_included_files(&root, &config);
    files.sort();
    assert_eq!(files, ["Tools/a.ts", "Tools/deep/b.ts"]);
    assert!(collect_included_files(&root, &ScanConfig::default()).is_empty());
    #[cfg(unix)]
    {
        crate::file_access::make_fifo(&root.join("Tools/pipe.ts"));
        std::os::unix::fs::symlink("pipe.ts", root.join("Tools/link.ts")).unwrap();
        let mut files = collect_included_files(&root, &config);
        files.sort();
        assert_eq!(files, ["Tools/a.ts", "Tools/deep/b.ts", "Tools/link.ts", "Tools/pipe.ts"]);
    }
    fs::remove_dir_all(&root).unwrap();
}
