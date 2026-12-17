// codechi:test rit
use super::nearest_ancestor_match::nearest_ancestor_match;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork terraform.ts:115-122.
#[test]
fn zut_nearest_ancestor_match_picks_the_closest_directory_above() {
    let at = |id: &str, path: &str| node(id, NodeKind::Variable, "x", "var.x", path, Language::Terraform, 1);
    let candidates = [
        at("root", "variables.tf"),
        at("mid", "envs/variables.tf"),
        at("mid-second", "envs/more.tf"),
        at("sibling", "other/variables.tf"),
    ];
    let rows = [
        ("envs/prod", Some("mid")),
        ("envs", Some("root")),
        ("other/deep/er", Some("sibling")),
        ("modules/a", Some("root")),
        ("", None),
    ];
    for (ref_dir, expected) in rows {
        let found = nearest_ancestor_match(&candidates, ref_dir).map(|n| n.id.as_str());
        assert_eq!(found, expected, "ref_dir {ref_dir:?}");
    }
    assert_eq!(nearest_ancestor_match(&candidates[1..2], "envs").map(|n| n.id.as_str()), None);
}
