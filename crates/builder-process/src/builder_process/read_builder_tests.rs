// codechi:test zit
use std::sync::Arc;

use super::builder_client_test_support::script;
use super::client_shared::ClientShared;
use super::spawn_builder::spawn_builder;

mod integration {
    use super::*;

    #[test]
    fn lines_that_are_not_the_protocol_are_skipped_and_the_exit_is_handled() {
        let body = r#"printf '\nrunning 1 test\n'; printf 'noise {"op":"ready","pid":1}\n'; printf '{"op":"ready","pid":1}\n'"#;
        let (options, logged) = script(body);
        let shared = Arc::new(ClientShared::new(options));
        spawn_builder(&shared, &mut shared.lock());
        assert!(logged.wait_for("exited (exit status: 0); restarting", 1));
        let state = shared.lock();
        assert!(state.child.is_none() && !state.up);
        assert!(state.restart_at.is_some(), "the next builder is scheduled");
    }
}
