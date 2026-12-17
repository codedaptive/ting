// codechi:test zut
use super::coarsen::{coarsen, MAX_AREAS};

fn groups(keys: &[&str]) -> Vec<(String, Vec<String>)> {
    keys.iter()
        .map(|k| (k.to_string(), vec![format!("{k}f.rs")]))
        .collect()
}
fn keys(groups: &[(String, Vec<String>)]) -> Vec<&str> {
    groups.iter().map(|(k, _)| k.as_str()).collect()
}

#[test]
fn max_areas_is_five() {
    assert_eq!(MAX_AREAS, 5);
}

#[test]
fn a_group_folds_into_its_existing_parent_first() {
    let mut g = groups(&["src/", "src/a/", "lib/b/c/"]);
    coarsen(&mut g, 2);
    assert_eq!(
        g,
        [
            (
                "src/".to_string(),
                vec!["src/f.rs".to_string(), "src/a/f.rs".to_string()]
            ),
            ("lib/b/c/".to_string(), vec!["lib/b/c/f.rs".to_string()]),
        ]
    );
}

#[test]
fn a_created_parent_goes_last() {
    let mut g = groups(&["a/b/", "c/"]);
    coarsen(&mut g, 1);
    assert_eq!(keys(&g), ["c/", "a/"]);
}

#[test]
fn root_and_top_level_groups_are_never_folded_into_an_empty_parent() {
    let mut g = groups(&["(root)", "a/", "b/", "c/", "d/", "x/y/"]);
    coarsen(&mut g, MAX_AREAS);
    assert_eq!(keys(&g), ["(root)", "a/", "b/", "c/", "d/", "x/"]);
}
