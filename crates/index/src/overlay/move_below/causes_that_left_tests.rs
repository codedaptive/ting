// codechi:test zut
use super::causes_that_left::causes_that_left;
use ::store::layer_file::OverrideCause::{ModuleConfigurationFile, Name, UnpairedNode};

#[test]
fn lists_only_departed_parts_in_cause_order() {
    let names = ["z".into(), "a".into(), "keep".into()].into();
    let configurations = ["go.mod".into(), "Cargo.toml".into()].into();
    let nodes = ["old".into(), "same".into()].into();
    for (case, after, files, ids, expected) in [
        ("unchanged", &names, &configurations, &nodes, vec![]),
        (
            "removed, kept and added",
            &["keep".into(), "new".into()].into(),
            &["Cargo.toml".into(), "pyproject.toml".into()].into(),
            &["same".into(), "added".into()].into(),
            vec![
                Name("a".into()),
                Name("z".into()),
                ModuleConfigurationFile("go.mod".into()),
                UnpairedNode("old".into()),
            ],
        ),
    ] {
        assert_eq!(
            causes_that_left(&names, after, &configurations, files, &nodes, ids),
            expected,
            "{case}"
        );
    }
}
