// codechi:test rit
//! Discovery without git, and git's ignore sources: the fork's `Directory Exclusion`, `Nested .gitignore
//! node_modules exclusion (#1567)` and `.gitignore` robustness cases in `__tests__/extraction.test.ts`.

use ::source_files::build_default_ignore;
use ::source_files::ScanConfig;

use crate::discovery_support::{git, make_repo, scan, temp_tree, write};

#[test]
fn a_walk_honours_gitignores_skips_git_internals_and_returns_slash_paths() {
    let t = temp_tree("walk");
    write(&t.root, "src/index.ts", "export const x = 1;");
    write(&t.root, "packages/app/src/index.ts", "x");
    write(&t.root, "packages/app/node_modules/pkg/index.js", "x");
    write(&t.root, "app/src/keep.ts", "x");
    write(&t.root, "app/src/skip.ts", "x");
    write(&t.root, "app/.gitignore", "src/skip.ts\n");
    write(&t.root, "other/src/skip.ts", "x");
    write(&t.root, ".git/objects/pack.ts", "x");
    write(&t.root, "src/components/Button.tsx", "x");
    write(&t.root, ".gitignore", "node_modules/\n");
    let files = scan(&t.root, &ScanConfig::default());
    assert_eq!(
        files,
        ["app/src/keep.ts", "other/src/skip.ts", "packages/app/src/index.ts", "src/components/Button.tsx", "src/index.ts"]
    );
}

fn plant_nested_node_modules(root: &std::path::Path) {
    write(root, "frontend/src/app.ts", "x");
    write(root, "extension/src/ext.ts", "x");
    write(root, "root.ts", "x");
    write(root, "frontend/.gitignore", "/node_modules\n");
    write(root, "extension/.gitignore", "node_modules/\n");
    for sub in ["frontend", "extension"] {
        for i in 0..8 {
            write(root, &format!("{sub}/node_modules/pkg{i}/index.js"), "x");
            write(root, &format!("{sub}/node_modules/pkg{i}/node_modules/n{i}/lib.ts"), "x");
        }
    }
}

#[test]
fn nested_gitignores_keep_node_modules_out_on_both_paths() {
    let expected = ["extension/src/ext.ts", "frontend/src/app.ts", "root.ts"];
    let t = temp_tree("nested-nm");
    plant_nested_node_modules(&t.root);
    write(&t.root, ".gitignore", "*.log\nfrontend/node_modules/\nfrontend/.angular/\n");
    assert_eq!(scan(&t.root, &ScanConfig::default()), expected);
    make_repo(&t.root);
    assert_eq!(scan(&t.root, &ScanConfig::default()), expected);
}

#[test]
fn a_bad_or_encrypted_gitignore_never_stops_the_scan() {
    let t = temp_tree("bad-gi");
    write(&t.root, "src/real.ts", "x");
    write(&t.root, "build/out.ts", "x");
    write(&t.root, ".gitignore", "build/\n\\\\[\n");
    assert_eq!(scan(&t.root, &ScanConfig::default()), ["src/real.ts"]);
    let mut dlp = vec![0u8, 0];
    dlp.extend("[notice][user]".encode_utf16().flat_map(u16::to_le_bytes));
    dlp.extend([0x5b, 0x99, 0xc3, 0x28, 0x5c, 0x5b, 0xff, 0xfd]);
    std::fs::write(t.root.join(".gitignore"), dlp).unwrap();
    assert!(scan(&t.root, &ScanConfig::default()).contains(&"src/real.ts".to_string()));
}

#[test]
fn info_exclude_and_core_excludes_file_apply_on_both_paths() {
    let t = temp_tree("excludes");
    let root = t.root.join("repo");
    git(&t.root, &["init", "-q", "repo"]);
    write(&t.root, "global-excludes", "scratch/\n");
    git(&root, &["config", "core.excludesFile", &t.root.join("global-excludes").to_string_lossy()]);
    write(&root, ".git/info/exclude", "worktrees/\n**/.claude/worktrees/\n");
    write(&root, "app.ts", "x");
    write(&root, "scratch/hidden.ts", "x");
    write(&root, "worktrees/hidden.ts", "x");
    write(&root, ".claude/worktrees/agent-1/src.ts", "x");
    let ig = build_default_ignore(&root);
    assert!(!ig.ignores("app.ts"));
    assert!(ig.ignores("scratch/") && ig.ignores("scratch/tmp.ts"));
    assert!(ig.ignores(".claude/worktrees/agent-1/src.ts") && ig.ignores(".claude/worktrees/"));
    assert_eq!(scan(&root, &ScanConfig::default()), ["app.ts"]);
    // A broken index makes every listing fail: the walk takes over and keeps both exclude sources.
    write(&root, ".git/index", "not a git index");
    assert_eq!(scan(&root, &ScanConfig::default()), ["app.ts"]);
}
