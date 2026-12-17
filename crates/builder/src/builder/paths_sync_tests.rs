// codechi:test zit
use super::{PathsSync, RefusalReason, RefusedPath};

#[test]
fn paths_sync_reads_and_writes_its_camel_case_wire_shape() {
    let rows = [
        (RefusalReason::OutsideRoot, r#"{"accepted":["src/a.rs"],"refused":[{"path":"../x.rs","reason":"outsideRoot"}],"changed":1}"#),
        (RefusalReason::NotIndexable, r#"{"accepted":["src/a.rs"],"refused":[{"path":"../x.rs","reason":"notIndexable"}],"changed":1}"#),
        (RefusalReason::Ignored, r#"{"accepted":["src/a.rs"],"refused":[{"path":"../x.rs","reason":"ignored"}],"changed":1}"#),
    ];
    for (reason, wire) in rows {
        let answer = PathsSync {
            accepted: vec!["src/a.rs".into()],
            refused: vec![RefusedPath { path: "../x.rs".into(), reason }],
            changed: 1,
        };
        assert_eq!(serde_json::to_string(&answer).unwrap(), wire, "{reason:?} writes");
        assert_eq!(serde_json::from_str::<PathsSync>(wire).unwrap(), answer, "{reason:?} reads");
    }
}
