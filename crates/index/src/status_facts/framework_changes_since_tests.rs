// codechi:test zit
use super::{framework_changes_since, FrameworkChanges};

#[test]
fn zut_framework_changes_since() {
    let react = Some(r#"["react"]"#);
    let vue = Some(r#"["vue"]"#);
    let empty = Some("[]");
    for (since, at_index, now, expected) in [
        (Some(r#"{"added":["react"]}"#), None, None, Some((vec!["react"], vec![]))),
        (Some(r#"{"removed":["vue"]}"#), None, None, Some((vec![], vec!["vue"]))),
        (Some(""), None, None, None),
        (Some("not json"), None, None, None),
        (Some(r#"{"added":"react","removed":42}"#), None, None, None),
        (
            Some(r#"{"added":[false,"react",null],"removed":[7,"vue"]}"#),
            vue,
            None,
            Some((vec!["react"], vec!["vue"])),
        ),
        (None, None, react, None),
        (None, Some(""), react, None),
        (None, Some("{}"), react, None),
        (None, Some(r#"["vue",2]"#), react, None),
        (None, vue, None, None),
        (None, vue, Some(""), None),
        (None, vue, Some(r#"["react",2]"#), None),
        (None, vue, vue, None),
        (None, vue, empty, Some((vec![], vec!["vue"]))),
        (None, empty, react, Some((vec!["react"], vec![]))),
        (
            None,
            Some(r#"["vue","shared"]"#),
            Some(r#"["react","shared"]"#),
            Some((vec!["react"], vec!["vue"])),
        ),
        (None, Some(r#"["vue","react"]"#), Some(r#"["react","vue"]"#), None),
        (
            Some(r#"{"added":["z","a","z"],"removed":["y","b","y"]}"#),
            Some(r#"["y","c"]"#),
            Some(r#"["z","d"]"#),
            Some((vec!["a", "d", "z"], vec!["b", "c", "y"])),
        ),
    ] {
        assert_eq!(
            framework_changes_since(since, at_index, now),
            expected.map(|(added, removed)| FrameworkChanges {
                added: added.into_iter().map(str::to_owned).collect(),
                removed: removed.into_iter().map(str::to_owned).collect(),
            }),
            "{since:?}, {at_index:?}, {now:?}"
        );
    }
}
