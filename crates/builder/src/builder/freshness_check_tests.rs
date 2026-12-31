// codechi:test zut
use super::FreshnessCheck;

#[test]
fn freshness_check_wire_names() {
    for (check, name) in [
        (FreshnessCheck::Current, "current"),
        (FreshnessCheck::SyncQueued, "syncQueued"),
    ] {
        assert_eq!(serde_json::to_value(check).unwrap(), name);
        assert_eq!(serde_json::from_value::<FreshnessCheck>(name.into()).unwrap(), check);
    }
}
