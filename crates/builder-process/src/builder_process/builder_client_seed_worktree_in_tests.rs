// codechi:test rit
use super::builder_client_test_support::{assert_sends_folder, script};
use super::BuilderClient;
use ::builder::SeedOutcome;

/// The failure a builder answers any first request other than `seedWorktree` for `/x/r` with.
const NOT_SEED: &str = "not a seedWorktree request for /x/r";

/// A builder answering its first request with `answer` when that request is `seedWorktree` with `projectPath` `/x/r`,
/// and with a `NOT_SEED` failure otherwise.
fn answering(answer: &str) -> BuilderClient {
    let body = format!(
        r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"seedWorktree"'*)
    case "$line" in
      *'"projectPath":"/x/r"'*) printf '%s\n' '{answer}';;
      *) printf '{{"id":1,"ok":false,"error":"{NOT_SEED}","errorName":"Error"}}\n';;
    esac;;
  *) printf '{{"id":1,"ok":false,"error":"{NOT_SEED}","errorName":"Error"}}\n';;
esac
read -r line"#
    );
    BuilderClient::start(script(&body).0)
}

mod integration {
    use super::*;

    #[test]
    fn seed_worktree_in_sends_its_folder() {
        assert_sends_folder(|client, folder| {
            client.seed_worktree_in("/x/r", folder);
        });
    }

    #[test]
    fn seed_worktree_in_answers_the_builders_seed_outcome() {
        let failed = |message: &str| SeedOutcome::Failed { message: message.into() };
        let rows = [
            (r#"{"id":1,"ok":true,"result":{"kind":"seeded","root":"/x/r"}}"#, SeedOutcome::Seeded { root: "/x/r".into() }),
            (r#"{"id":1,"ok":true,"result":{"kind":"alreadyIndexed","root":"/x/r"}}"#, SeedOutcome::AlreadyIndexed { root: "/x/r".into() }),
            (r#"{"id":1,"ok":true,"result":{"kind":"noSibling"}}"#, SeedOutcome::NoSibling),
            (r#"{"id":1,"ok":true,"result":{"kind":"failed","message":"copy failed"}}"#, failed("copy failed")),
            (r#"{"id":1,"ok":false,"error":"the seed broke","errorName":"Error"}"#, failed("the seed broke")),
        ];
        for (answer, expected) in rows {
            assert_eq!(answering(answer).seed_worktree_in("/x/r", None), expected, "{answer}");
        }
    }

    #[test]
    fn a_seed_reply_that_is_not_a_seed_outcome_is_a_failure() {
        for answer in [r#"{"id":1,"ok":true}"#, r#"{"id":1,"ok":true,"result":{"kind":"ready","root":"/x/r"}}"#] {
            match answering(answer).seed_worktree_in("/x/r", None) {
                SeedOutcome::Failed { message } => assert!(message.contains("not a seed outcome"), "{answer}: {message}"),
                other => panic!("{answer}: expected a failure, got {other:?}"),
            }
        }
    }
}
