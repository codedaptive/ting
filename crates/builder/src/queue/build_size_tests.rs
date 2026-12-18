// codechi:test zit
use super::{BuildSize, QueuedJob};

#[test]
fn persisted_size_defaults_to_large_and_round_trips() {
    for (row, expected, label) in [
        (r#"{"kind":"cold-build","root":"/a"}"#, BuildSize::Large, serde_json::Value::Null),
        (r#"{"kind":"cold-build","root":"/a","size":"small"}"#, BuildSize::Small, serde_json::json!("small")),
    ] {
        let job: QueuedJob = serde_json::from_str(row).unwrap();
        assert_eq!(job.size, expected, "{row}");
        let value = serde_json::to_value(&job).unwrap();
        assert_eq!(value["size"], label);
        assert_eq!(serde_json::from_value::<QueuedJob>(value).unwrap(), job);
    }
}
