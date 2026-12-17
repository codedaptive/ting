// codechi:test zut
use super::SeedOutcome;

#[test]
fn each_outcome_is_written_by_its_kind_and_read_back() {
    let rows = [
        (SeedOutcome::Seeded { root: "/p".into() }, r#"{"kind":"seeded","root":"/p"}"#),
        (SeedOutcome::AlreadyIndexed { root: "/p".into() }, r#"{"kind":"alreadyIndexed","root":"/p"}"#),
        (SeedOutcome::NoSibling, r#"{"kind":"noSibling"}"#),
        (SeedOutcome::Failed { message: "no copy".into() }, r#"{"kind":"failed","message":"no copy"}"#),
    ];
    for (outcome, wire) in rows {
        assert_eq!(serde_json::to_string(&outcome).unwrap(), wire, "{outcome:?}");
        assert_eq!(serde_json::from_str::<SeedOutcome>(wire).unwrap(), outcome, "{wire}");
    }
}
