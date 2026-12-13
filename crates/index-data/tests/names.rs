use index_data::{IndexPhase, ProjectKind};
use serde_json::{from_value, json, to_value};

#[test]
fn project_kinds() {
    for (kind, name) in [(ProjectKind::Index, "index"), (ProjectKind::Overlay, "overlay")] {
        assert_eq!(String::from(kind), name);
        assert_eq!(ProjectKind::try_from(name.to_owned()), Ok(kind));
        assert_eq!(to_value(kind).unwrap(), name);
        assert_eq!(from_value::<ProjectKind>(json!(name)).unwrap(), kind);
    }
    for name in ["", "Index", "other"] {
        assert_eq!(
            ProjectKind::try_from(name.to_owned()),
            Err(format!("unknown project kind {name:?}"))
        );
        assert!(from_value::<ProjectKind>(json!(name)).is_err());
    }
}

#[test]
fn phase_names_and_labels() {
    use IndexPhase::*;
    for (phase, name, label) in [
        (Scanning, "scanning", Some("Scanning files...")),
        (Parsing, "parsing", Some("Parsing code...")),
        (Storing, "storing", None),
        (Resolving, "resolving", Some("Resolving refs...")),
        (Linking, "linking", Some("Linking dynamic dispatch...")),
    ] {
        assert_eq!(phase.label(), label);
        assert_eq!(phase.progress_name(), name);
        assert_eq!(to_value(phase).unwrap(), name);
    }
    assert!(from_value::<IndexPhase>(json!("Loading")).is_err());
}
