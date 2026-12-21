// codechi:test rit
//! Grep limits and full hit counts through the built binary and a machine server.

use crate::cli_server::Server;
use crate::process_slot::process_slot;
use crate::repo::Repo;

#[test]
fn zit_grep_limit_and_full_hit_count() {
    let _slot = process_slot(false);
    let fixture = Repo::new("grep-limit");
    let root = fixture.repo();
    let source: String = (1..=301)
        .map(|i| format!("export const t{i} = \"TOKEN {i}\";\n"))
        .collect();
    std::fs::write(root.join("src/tokens.ts"), source).unwrap();
    let state = fixture.dir.join("state");
    let server = Server::new(state.clone());
    let init = server.command(&root).args(["init", "-y"]).arg(&root).output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    let first = server.command(&root).args(["grep", "TOKEN"]).output().unwrap();
    assert_eq!(first.status.code(), Some(0), "first grep: {}", String::from_utf8_lossy(&first.stderr));
    crate::wait_for_catch_up::wait_for_catch_up(&state, &root, 0);

    let rows: &[(&[&str], usize, bool, bool)] = &[
        (&["grep", "TOKEN"], 300, true, false),
        (&["grep", "TOKEN", "--limit", "301"], 301, false, false),
        (&["grep", "TOKEN", "--limit=301"], 301, false, false),
        (&["grep", "TOKEN 301"], 1, false, false),
        (&["grep", "TOKEN", "--json"], 300, true, true),
        (&["grep", "TOKEN", "--limit=301", "--json"], 301, false, true),
    ];
    let mut failed = Vec::new();
    for &(args, hits, truncated, json) in rows {
        let result = std::panic::catch_unwind(|| {
            let output = server.command(&root).args(args).output().unwrap();
            let out = String::from_utf8(output.stdout).unwrap();
            let err = String::from_utf8(output.stderr).unwrap();
            assert_eq!((output.status.code(), err.as_str()), (Some(0), ""), "{args:?}: {out}");
            if json {
                let value: serde_json::Value = serde_json::from_str(&out).unwrap();
                assert_eq!(value["allHits"], 301, "{args:?}");
                assert_eq!(value["totalHits"], hits, "{args:?}");
                assert_eq!(value["truncated"]["hits"], if truncated { 1 } else { 0 }, "{args:?}");
                assert!(out.find("\"truncated\"").unwrap() < out.find("\"allHits\"").unwrap(), "{args:?}");
            } else {
                assert!(out.lines().next().unwrap().contains(&format!(" — {hits} hits ")), "{args:?}: {out}");
                assert_eq!(out.lines().filter(|line| line.starts_with("  L")).count(), hits, "{args:?}");
                if truncated {
                    assert!(out.contains("(truncated: 1 more hit beyond the cap — narrow with --in or refine the pattern)\nShowing 300 of 301 hits; pass --limit 301 to show all."), "{args:?}: {out}");
                } else {
                    assert!(!out.lines().any(|line| line.starts_with("Showing ")), "{args:?}: {out}");
                    assert!(!out.contains("(truncated:"), "{args:?}: {out}");
                }
            }
        });
        if result.is_err() {
            failed.push(args);
        }
    }
    assert!(failed.is_empty(), "failed grep cases: {failed:?}");
}
