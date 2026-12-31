// codechi:test zut
use ::store::location::KeptReason;
use crate::{IndexRemoval, KeptIndexEntry, KeptIndexReason};

#[test]
fn kept_reason_conversion_and_wire_format() {
    for (source, expected, wire) in [
        (KeptReason::Foreign, KeptIndexReason::Foreign, "foreign"),
        (KeptReason::EditedGitignore, KeptIndexReason::EditedGitignore, "editedGitignore"),
        (KeptReason::Link, KeptIndexReason::Link, "link"),
        (KeptReason::Lock, KeptIndexReason::Lock, "lock"),
        (KeptReason::KeyHeld, KeptIndexReason::KeyHeld, "keyHeld"),
    ] {
        let actual = KeptIndexReason::from(source);
        assert_eq!(actual, expected, "{wire}");
        assert_eq!(serde_json::to_value(&actual).unwrap(), wire);
        assert_eq!(serde_json::from_value::<KeptIndexReason>(wire.into()).unwrap(), expected);
    }
    for (removal, json) in [
        (
            IndexRemoval {
                removed: true,
                kept: vec![KeptIndexEntry { path: "/r/.ccting/notes.txt".into(), reason: KeptIndexReason::Foreign }],
                unlinked: vec![],
            },
            r#"{"removed":true,"kept":[{"path":"/r/.ccting/notes.txt","reason":"foreign"}]}"#,
        ),
        (
            IndexRemoval { removed: true, kept: vec![], unlinked: vec!["/r/.ccting".into()] },
            r#"{"removed":true,"kept":[],"unlinked":["/r/.ccting"]}"#,
        ),
    ] {
        assert_eq!(serde_json::to_string(&removal).unwrap(), json);
        assert_eq!(serde_json::from_str::<IndexRemoval>(json).unwrap(), removal);
    }
}
