//! `tool/fork.sh open-dbs [server|builder]`, the same contract as the Tessera side's: with no argument or `server` it
//! lists the codegraph.db files the process in `<state>/server.pid` holds open, with `builder` those of the process in
//! `<state>/builder.pid`, and any other argument is a usage error (exit 2). The holders are detached sleeps.
use std::fs;

use crate::tessera_side::{detached_holder, Leftovers};
use crate::test_dir::TestDir;

use super::fork_stop_tests::{adapter, fork_setup};
use super::run_sh;

fn fork_open_dbs_names_the_server_or_the_builder_and_refuses_anything_else() {
    let root = TestDir::new("cleanup-fork-open-dbs");
    let (_fork, state, mut env) = fork_setup(&root.path);
    // lsof lives in /usr/sbin on macOS.
    let path = format!("{}:/usr/sbin:/usr/bin:/bin", std::env::var("PATH").unwrap_or_default());
    env.push(("PATH".to_string(), path));
    let [served, built] = ["served", "built"].map(|repo| {
        let db = root.path.join(repo).join(".codegraph/codegraph.db");
        fs::create_dir_all(db.parent().unwrap()).unwrap();
        fs::write(&db, "").unwrap();
        db.canonicalize().unwrap().display().to_string()
    });
    let (server, builder) = (detached_holder(&[served.clone()]), detached_holder(&[built.clone()]));
    let _left = Leftovers { root: root.path.clone(), pids: vec![server, builder] };
    fs::write(state.join("server.pid"), format!("{{\"pid\": {server}}}\n")).unwrap();
    fs::write(state.join("builder.pid"), format!("{{\"pid\": {builder}}}\n")).unwrap();
    for (args, expected) in [
        (vec!["fork", "open-dbs"], format!("{served}\n")),
        (vec!["fork", "open-dbs", "server"], format!("{served}\n")),
        (vec!["fork", "open-dbs", "builder"], format!("{built}\n")),
    ] {
        let run = run_sh(&adapter(), &args, &env);
        assert_eq!((run.code, run.stdout.as_str()), (0, expected.as_str()), "{args:?}: {}", run.stderr);
    }
    let wrong = run_sh(&adapter(), &["fork", "open-dbs", "client"], &env);
    assert_eq!((wrong.code, wrong.stdout.as_str()), (2, ""), "open-dbs client: {}", wrong.stderr);
}

case_table! {
    fork_open_dbs_names_the_server_or_the_builder_and_refuses_anything_else,
}
