//! Unit 1 behaviour 2: `version` prints one line `tessera <TESSERA_COMMIT>`, else `tessera <first 12 hex of the
//! binary's sha256>`.
use std::process::Command;

use super::{run_adapter, side_dir, side_env};

fn version_names_tessera_commit_when_set() {
    let dir = side_dir("version-commit");
    let mut env = side_env(&dir.path);
    env.push(("TESSERA_COMMIT".to_string(), "7e5457a".to_string()));
    let run = run_adapter(&dir.path, &["version"], &env);
    assert_eq!((run.code, run.stdout.as_str()), (0, "tessera 7e5457a\n"), "{run:?}");
}

fn version_names_the_binary_hash_without_a_commit() {
    let dir = side_dir("version-hash");
    let out = Command::new("shasum")
        .args(["-a", "256"])
        .arg(dir.path.join("fake/tessera"))
        .output()
        .expect("shasum runs");
    let hash = String::from_utf8_lossy(&out.stdout)[..12].to_string();
    let run = run_adapter(&dir.path, &["version"], &side_env(&dir.path));
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.stdout, format!("tessera {hash}\n"));
}

case_table! {
    version_names_tessera_commit_when_set,
    version_names_the_binary_hash_without_a_commit,
}
