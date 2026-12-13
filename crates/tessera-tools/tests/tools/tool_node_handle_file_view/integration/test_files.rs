use super::*;

/// A test file on disk (`tests/x.test.ts`) with one function and no dependents.
fn test_file_project(label: &str) -> TestProject {
    let check = symbol("t", NodeKind::Function, "checks", "tests/x.test.ts", 2);
    source_project(
        label,
        &[("tests/x.test.ts", "// t\nit('checks', () => {});\n")],
        &[check],
        &[],
    )
}

pub(super) fn rit_a_test_file_symbol_map_header_carries_the_test_file_label() {
    let project = test_file_project("view-test-symbols");
    let text = view(&project, "tests/x.test.ts", None, None, true);
    assert_eq!(
        text.lines().next(),
        Some("**tests/x.test.ts** · test file — 1 symbol, no other indexed file depends on it"),
        "{text}"
    );
}

pub(super) fn rit_a_test_config_file_header_carries_the_test_file_label() {
    let config = file_record("tests/fixtures/app.yaml", Language::Yaml, 1);
    let key = Node {
        language: Language::Yaml,
        ..symbol("k", NodeKind::Constant, "db.host", "tests/fixtures/app.yaml", 1)
    };
    let yaml = TestProject::with_rows("view-test-config", &[key], &[], &[config], false);
    std::fs::create_dir_all(yaml.root().join("tests/fixtures")).unwrap();
    std::fs::write(yaml.root().join("tests/fixtures/app.yaml"), "db:\n  host: x\n").unwrap();
    let text = view(&yaml, "tests/fixtures/app.yaml", None, None, false);
    assert!(
        text.starts_with("**tests/fixtures/app.yaml** · test file — configuration/data file, no other indexed file depends on it\n\n"),
        "{text}"
    );
}

pub(super) fn rit_an_unreadable_test_file_header_carries_the_test_file_label() {
    let project = test_file_project("view-test-gone");
    std::fs::remove_file(project.root().join("tests/x.test.ts")).unwrap();
    std::os::unix::fs::symlink(project.root().join("absent"), project.root().join("tests/x.test.ts")).unwrap();
    let text = view(&project, "tests/x.test.ts", None, None, false);
    assert!(
        text.starts_with("**tests/x.test.ts** · test file — could not read from disk (it may have moved since indexing). no other indexed file depends on it\n\n"),
        "{text}"
    );
}
