// codechi:test zut
use super::graph_identity_fields_of::graph_identity_fields_of;
use crate::GraphTarget;
use ::store::identity::GraphIdentityFields;

#[test]
fn graph_identity_fields_of_takes_the_target_without_its_branch_or_folder() {
    let target = |branch: &str, dir: &str, parent: Option<&str>| GraphTarget {
        repository: "/repo/.git".into(),
        dir: dir.into(),
        branch: branch.into(),
        commit: "c1".into(),
        parent: parent.map(str::to_string),
        scope_digest: "s".into(),
    };
    let fields = |parent: Option<&str>, outside: &str| GraphIdentityFields {
        store_format: 15,
        extraction_version: ::index::EXTRACTION_VERSION,
        repository: "/repo/.git".into(),
        commit: "c1".into(),
        scope_digest: "s".into(),
        parent: parent.map(str::to_string),
        outside_inputs_digest: outside.into(),
    };
    for (row, target, outside, expected) in [
        ("a root graph", target("main", "/repo", None), "o", fields(None, "o")),
        ("a graph over a parent", target("zone", "/repo", Some("p")), "o", fields(Some("p"), "o")),
        ("another branch through another folder", target("request", "/repo/request", Some("p")), "o", fields(Some("p"), "o")),
        ("other outside inputs", target("zone", "/repo", Some("p")), "x", fields(Some("p"), "x")),
    ] {
        assert_eq!(graph_identity_fields_of(&target, outside), expected, "{row}");
    }
}
