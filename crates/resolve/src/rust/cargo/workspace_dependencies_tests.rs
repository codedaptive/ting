// codechi:test zut
use super::workspace_dependencies::workspace_dependencies;

#[test]
fn workspace_dependencies_by_key() {
    for (text, expected) in [
        ("[dependencies]\nlocal = \"1\"", vec![]),
        (
            "[workspace.dependencies]\nmy-key = { package = \"real\", path = \"lib\" }\n[dev-dependencies]\nx = \"1\"",
            vec![("my_key", "real", Some("lib"))],
        ),
    ] {
        let deps = workspace_dependencies(text);
        let actual: Vec<_> = deps
            .iter()
            .map(|(key, dep)| (key.as_str(), dep.pkg.as_str(), dep.path.as_deref()))
            .collect();
        assert_eq!(actual, expected, "{text}");
    }
}
