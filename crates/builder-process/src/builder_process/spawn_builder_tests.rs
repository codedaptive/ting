// codechi:test zit
use std::sync::Arc;

use super::builder_client_test_support::{script, HANG};
use super::client_shared::ClientShared;
use super::spawn_builder::spawn_builder;
use super::when_up::when_up;

#[test]
fn a_stopping_client_starts_nothing() {
    let (options, _) = script("");
    let shared = Arc::new(ClientShared::new(options));
    let mut state = shared.lock();
    state.stopping = true;
    spawn_builder(&shared, &mut state);
    assert!(state.child.is_none() && state.restart_at.is_none());
}

mod integration {
    use std::time::Instant;

    use super::*;

    #[test]
    fn the_child_gets_the_extra_variables_and_becomes_the_current_one() {
        let (mut options, _) = script(r#"printf '{"op":"ready","pid":1}\n'; printf '{"op":"released","root":"%s"}\n' "$EXTRA"; while IFS= read -r line; do :; done"#);
        options.envs.push(("EXTRA".into(), "/from/env".into()));
        let shared = Arc::new(ClientShared::new(options));
        shared.lock().held.insert(("/from/env".into(), None), ("/from/env".into(), None));
        spawn_builder(&shared, &mut shared.lock());
        assert_eq!(shared.lock().generation, 1);
        let (mut state, up) = when_up(&shared, shared.lock(), HANG);
        assert!(up);
        let deadline = Instant::now() + HANG;
        while !state.held.is_empty() {
            let now = Instant::now();
            assert!(now < deadline, "hang guard: waiting for the child to release $EXTRA");
            state = shared.wait(state, deadline - now);
        }
        assert!(state.child.is_some(), "the `released` naming $EXTRA arrived from the current child");
        assert_eq!(state.child.as_ref().map(|child| child.generation), Some(1));
        // Drop this stdin handle; the script ends once the resent ensure's clone, held only while it writes, is
        // gone too. Otherwise it waits on `read` until the test binary exits.
        state.child.as_mut().unwrap().stdin = None;
    }

    #[test]
    fn a_program_that_cannot_run_schedules_the_next_try() {
        let (mut options, _) = script("");
        options.program = "/nonexistent/tessera".into();
        let shared = Arc::new(ClientShared::new(options));
        let mut state = shared.lock();
        spawn_builder(&shared, &mut state);
        assert!(state.child.is_none());
        assert!(state.restart_at.is_some());
        assert_eq!(state.generation, 0);
    }
}
