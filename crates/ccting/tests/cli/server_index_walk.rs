// codechi:test rit
//! A command started below an initialized index, in a folder whose own index file (`DATABASE_FILENAME` in its index
//! folder) holds no index (a 0-byte file), answers from the initialized index above it (server spec rule 39: the
//! nearest index at or above its path), through the built binary and a machine server. `grep -p` names its index
//! root with no upward walk, so it says no index is at that folder.

use crate::process_slot::process_slot;
use crate::repo::Repo;
use crate::cli_server::Server;
use ::store::location::{DATABASE_FILENAME, DEFAULT_INDEX_DIR};
use std::path::Path;

const FILES: &[(&str, &str)] = &[
    ("src/util.ts", "export function util(x: number){ return x + 1; }\n"),
    ("src/helper.ts", "import { util } from './util';\nexport function helper(){ return util(1); }\n"),
    ("src/auth.ts", "export function parseToken(t: string){ return t.trim().length; }\n"),
];

/// What a row expects: exit 0 with each text on stdout, `checkpoint`'s exit 0 or 3, or exit 1 with exactly this
/// line on stderr and nothing on stdout.
enum Expect {
    Answer(&'static [&'static str]),
    Checkpoint,
    Fails(String),
}

#[test]
fn zit_a_command_below_a_zero_byte_index_answers_from_the_initialized_index_above() {
    let _slot = process_slot(false);
    let fixture = Repo::new("server-index-walk");
    let outer = fixture.repo();
    for (path, source) in FILES {
        std::fs::write(outer.join(path), source).unwrap();
    }
    let server = Server::new(fixture.dir.join("state"));
    let init = server.command(&outer).args(["init", "-y"]).arg(&outer).output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    let sub = outer.join("sub");
    std::fs::create_dir_all(sub.join(DEFAULT_INDEX_DIR)).unwrap();
    std::fs::write(sub.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME), "").unwrap();
    let elsewhere = fixture.dir.clone();
    let sub_arg = sub.to_str().unwrap();

    let callers: &[&str] = &["Callers of \"util\"", "helper", "src/helper.ts"];
    let explore: &[&str] = &["parseToken", "src/auth.ts"];
    let grep: &[&str] = &["src/auth.ts:L1"];
    let grep_no_index =
        format!("✗ no Ting index at {sub_arg} — run {} init there first\n", ::shared::PROGRAM_NAME);
    let rows: [(&str, &Path, Vec<&str>, Expect); 7] = [
        ("callers from sub", &sub, vec!["callers", "util"], Expect::Answer(callers)),
        ("callers -p sub", &elsewhere, vec!["callers", "util", "-p", sub_arg], Expect::Answer(callers)),
        ("checkpoint from sub", &sub, vec!["checkpoint"], Expect::Checkpoint),
        ("explore from sub", &sub, vec!["explore", "parseToken"], Expect::Answer(explore)),
        ("explore --path sub", &elsewhere, vec!["explore", "parseToken", "--path", sub_arg], Expect::Answer(explore)),
        ("grep from sub", &sub, vec!["grep", "parseToken"], Expect::Answer(grep)),
        ("grep -p sub", &elsewhere, vec!["grep", "parseToken", "-p", sub_arg], Expect::Fails(grep_no_index)),
    ];
    let mut failures = Vec::new();
    for (row, cwd, args, expect) in rows {
        let output = server.command(cwd).args(&args).output().unwrap();
        let code = output.status.code();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let ok = match expect {
            Expect::Answer(texts) => code == Some(0) && texts.iter().all(|text| stdout.contains(text)),
            Expect::Checkpoint => matches!(code, Some(0) | Some(3)) && !stderr.contains("not initialized"),
            Expect::Fails(line) => code == Some(1) && stdout.is_empty() && stderr == line,
        };
        if !ok {
            failures.push(format!("{row}: exit {code:?}; stdout {stdout:?}; stderr {stderr:?}"));
        }
    }
    assert!(failures.is_empty(), "{} of 7 rows failed:\n{}", failures.len(), failures.join("\n"));
}
