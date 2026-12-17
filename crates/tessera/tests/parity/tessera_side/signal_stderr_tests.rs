// codechi:test zit
use super::{run_adapter, side_dir, side_env, side_path};

#[test]
fn zit_signal_death_preserves_child_stderr() {
    let dir = side_dir("signal-stderr");
    let repo = side_path(&dir.path, "repo");
    dir.write(
        "fake/tessera",
        "#!/bin/sh\necho 'fake: about to die' >&2\nkill -9 $$\n",
    );
    let run = run_adapter(&dir.path, &["cli", &repo, "node"], &side_env(&dir.path));
    assert!(run.stderr.contains("fake: about to die"), "{run:?}");
    assert!(run.stderr.contains("SIGKILL"), "{run:?}");
}
