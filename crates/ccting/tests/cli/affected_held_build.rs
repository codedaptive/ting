// codechi:test rit
//! `affected` reports an unfinished index even while a job is held.

use crate::cli_server::{started, Server};
use crate::process_slot::process_slot;
use crate::repo::Repo;

const FILES: &[(&str, &str)] = &[
    ("src/auth.ts", "export function parseToken(t: string){ return t.trim().length; }\n"),
    ("src/auth.test.ts", "import { parseToken } from './auth';\ntest('a', () => parseToken('x'));\n"),
];

#[test]
fn zit_affected_during_a_held_job_carries_the_incomplete_index_line() {
    let _slot = process_slot(false);
    let fixture = Repo::new("affected-held-job");
    let root = fixture.repo();
    for (path, source) in FILES {
        std::fs::write(root.join(path), source).unwrap();
    }
    let server = Server::outside_root();
    let init = server.command(&root).args(["init", "-y"]).arg(&root).output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    let prime = started(&server, &root, &root, &["explore", "parseToken"]);
    assert_eq!(prime.status.code(), Some(0), "prime: {}", String::from_utf8_lossy(&prime.stderr));

    let store = ::store::Store::open_writer(&::store::location::database_path(&root)).unwrap();
    store.begin_index_job(1000).unwrap();
    store.close().unwrap();

    let output = server.command(&root).args(["affected", "src/auth.ts", "--quiet"]).output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(0), "{stdout}{stderr}");
    assert_eq!(stdout.trim(), "src/auth.test.ts");
    assert!(stderr.lines().any(|line| line.starts_with("May be missing edges: ") && line.contains("last build or sync did not finish")), "{stderr}");
    assert!(stderr.lines().any(|line| line.starts_with("Index: ")), "{stderr}");
}
