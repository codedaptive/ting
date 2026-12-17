// codechi:test zut
//! Fork `dart-libraries.ts:466-492`: `yamlPathDependencies`.

use super::yaml_path_dependencies::yaml_path_dependencies;

#[test]
fn dart_block_path_under_the_name() {
    let text = "dependencies:\n  repo:\n    # local\n    path: ../repo # here\n  other: ^1.0.0\n";
    assert_eq!(yaml_path_dependencies(text, "repo"), vec!["../repo".to_owned()]);
}

#[test]
fn dart_flow_mapping_path() {
    let text = "dependencies:\n  repo: {version: 1, path: 'packages/repo'}\n";
    assert_eq!(yaml_path_dependencies(text, "repo"), vec!["packages/repo".to_owned()]);
}

#[test]
fn dart_quoted_key_and_quoted_value() {
    let text = "dependencies:\n  \"repo\":\n    path: \"a b\"\n";
    assert_eq!(yaml_path_dependencies(text, "repo"), vec!["a b".to_owned()]);
}

#[test]
fn dart_git_path_one_level_deeper_does_not_count() {
    let text = "dependencies:\n  repo:\n    git:\n      url: x\n      path: sub\n";
    assert!(yaml_path_dependencies(text, "repo").is_empty());
}

#[test]
fn dart_an_unindented_key_is_no_dependency() {
    assert!(yaml_path_dependencies("repo:\n  path: x\n", "repo").is_empty());
}
