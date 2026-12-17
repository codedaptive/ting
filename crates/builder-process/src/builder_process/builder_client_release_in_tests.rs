// codechi:test rit
use super::apply_message::apply_message;
use super::builder_client_test_support::{assert_sends_folder, script, ANSWERING, LIMIT};
use super::when_up::when_up;
use super::BuilderClient;
use ::builder::{BuilderFreshness, BuilderPush, BuilderToServer};

fn fresh() -> BuilderFreshness {
    BuilderFreshness { root: "/x/r".into(), watching: true, degraded_reason: None, recovering: false, pending_files: vec![] }
}

mod integration {
    use super::*;

    // Releasing a root in one folder forgets that hold only; the root's hold in the other folder keeps its freshness
    // and stays held (SPEC rule 39).
    #[test]
    fn release_in_sends_its_folder_and_forgets_that_folder_only() {
        assert_sends_folder(|client, folder| client.release_in("/x/r", folder));
        for (released, remaining) in [(Some("cg-alt"), None), (None, Some("cg-alt"))] {
            let client = BuilderClient::start(script(ANSWERING).0);
            {
                let (mut state, up) = when_up(&client.shared, client.shared.lock(), LIMIT);
                assert!(up, "the stand-in came up");
                for folder in [None, Some("cg-alt")] {
                    let push = BuilderPush::Freshness { state: fresh(), folder: folder.map(str::to_string) };
                    apply_message(&mut state, BuilderToServer::Push(push));
                    state.open_held.insert(("/x/r".into(), folder.map(str::to_string)));
                    state.held.insert(("/x/r".into(), folder.map(str::to_string)), ("/x/r".into(), folder.map(str::to_string)));
                }
            }
            client.release_in("/x/r", released);
            assert_eq!(client.freshness_in("/x/r", remaining), Some(fresh()), "{released:?}");
            assert_eq!(client.freshness_in("/x/r", released), None, "{released:?}");
            assert_eq!(client.shared.lock().open_held, [("/x/r".into(), remaining.map(str::to_string))].into());
            let held: Vec<_> = client.shared.lock().held.keys().cloned().collect();
            assert_eq!(held, vec![("/x/r".to_string(), remaining.map(str::to_string))], "{released:?}");
        }
    }
}
