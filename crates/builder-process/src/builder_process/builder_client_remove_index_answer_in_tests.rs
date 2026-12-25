// codechi:test zit
use super::builder_client_test_support::{script, LIMIT};
use super::when_up::when_up;
use super::BuilderClient;
use ::builder::RemoveAnswer;
use ::watch_sync::WatchSyncError;

mod integration {
    use super::*;

    #[test]
    fn remove_index_answer_in_resends_once_after_builder_exit() {
        let mut failed = Vec::new();
        for (name, second_answers) in [("both-exit", false), ("second-answers", true)] {
            let result = std::panic::catch_unwind(|| {
                let dir = ::repo_state::git::temp_dir(&format!("uninit-resend-{name}"));
                let taken = dir.join("taken");
                let requests = dir.join("requests");
                let body = format!(
                    r#"printf '{{"op":"ready","pid":1}}\n'
while IFS= read -r line; do
  case "$line" in
    *'"op":"removeIndex"'*)
      printf 'request\n' >> '{requests}'
      if [ -e '{taken}' ] && [ '{second_answers}' = true ]; then
        id=$(printf '%s' "$line" | sed -e 's/.*"id":\([0-9]*\).*/\1/')
        printf '{{"id":%s,"ok":true,"result":{{"removed":true,"kept":["keep.txt"],"keptReasons":{{"keep.txt":"foreign"}},"unlinked":[]}}}}\n' "$id"
      else
        : > '{taken}'; exit 1
      fi;;
  esac
done"#,
                    taken = taken.display(),
                    requests = requests.display(),
                );
                let (options, logged) = script(&body);
                let client = BuilderClient::start(options);
                assert!(when_up(&client.shared, client.shared.lock(), LIMIT).1, "{name}: builder did not start");
                let answer = client.remove_index_answer_in("/x/r", None);
                if second_answers {
                    assert_eq!(answer, Ok(RemoveAnswer {
                        removed: true,
                        kept: vec!["keep.txt".into()],
                        kept_reasons: [("keep.txt".into(), "foreign".into())].into_iter().collect(),
                        unlinked: vec![],
                    }), "{name}");
                } else {
                    assert_eq!(answer, Err(WatchSyncError::Failed(
                        "the index builder stopped before uninit finished, the index of /x/r may be left, run uninit again".into()
                    )), "{name}");
                }
                let exits = if second_answers { 1 } else { 2 };
                assert!(logged.wait_for("exited", exits), "{name}: missing exit log");
                assert_eq!(logged.count("exited"), exits, "{name}: unexpected exit count");
                assert_eq!(std::fs::read_to_string(&requests).unwrap(), "request\nrequest\n", "{name}: request count");
                let state = client.shared.lock();
                assert!(state.pending.is_empty() && state.held.is_empty() && state.building.is_empty(), "{name}: state remains");
            });
            if result.is_err() {
                failed.push(name);
            }
            eprintln!("{name}: {}", if result.is_ok() { "ok" } else { "FAILED" });
        }
        assert!(failed.is_empty(), "failed rows: {failed:?}");
    }
}
