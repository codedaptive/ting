use shared::test_support::TempDir;
use source_files_ignore::{build_default_ignore, DefaultIgnore};

fn with_project(lines: &[&str]) -> DefaultIgnore {
    let dir = TempDir::new("defaults");
    std::fs::write(dir.join(".gitignore"), lines.join("\n")).unwrap();
    build_default_ignore(&dir.path)
}

#[test]
fn project_negations_override_build_output_rules_but_keep_nested_dependencies_ignored() {
    let ig = with_project(&[]);
    assert!(!ig.ignores("src/build/page.tsx"));
    assert!(ig.ignores("src/build/bundle.js"));
    assert!(ig.ignores("src/build/node_modules/pkg/index.ts"));
    assert!(ig.ignores("build/index.ts"));

    let folder = with_project(&["!src/build/"]);
    assert!(!folder.ignores("src/build/bundle.js"));
    assert!(!folder.ignores("src/build/legacy/helper.js"));
    assert!(folder.ignores("src/build/node_modules/pkg/index.js"));
    let inner = with_project(&["!src/build/legacy/"]);
    assert!(!inner.ignores("src/build/legacy/helper.js"));
    assert!(inner.ignores("src/build/bundle.js"));
    assert!(!with_project(&["!src/build/bundle.js"]).ignores("src/build/bundle.js"));
}
