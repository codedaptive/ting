use super::ColdResolveFailed;
#[test]
fn shows_worker_reason() {
    assert_eq!(
        ColdResolveFailed {
            reason: "lost worker".into()
        }
        .to_string(),
        "cold resolve failed: lost worker"
    );
}
