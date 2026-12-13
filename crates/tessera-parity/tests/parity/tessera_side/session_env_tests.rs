//! Ting runs with its config under the sandbox HOME and without CODETEAM_SESSION or CCTING_TOKENS_SAVED (server spec
//! rules 27, 28 and 30): the adapter's children see XDG_CONFIG_HOME=PARITY_HOME/.config and neither variable whatever
//! the caller set, side_launch's Ting env is built the same way, and make_side_dirs and the scenario gate write Ting's
//! off switch into the run's home.
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use super::{fake_calls, run_adapter, side_dir, side_env, side_path};
use crate::test_dir::TestDir;

fn parity_dir() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity").display().to_string()
}

fn every_adapter_child_runs_with_the_sandbox_config_and_no_session() {
    // `cli` goes through tool/tessera.sh, `call` through tool/tessera_gate.sh, which also writes the off switch.
    let off_switch = Some("savings_line = false\n");
    let rows: [(&str, &[&str], _); 2] = [("cli", &["status"], None), ("call", &["status", "{}"], off_switch)];
    for (verb, rest, config) in rows {
        let dir = side_dir(&format!("session-{verb}"));
        let repo = side_path(&dir.path, "repo");
        let mut env = side_env(&dir.path);
        env.push(("CODETEAM_SESSION".to_string(), "leak".to_string()));
        env.push(("CCTING_TOKENS_SAVED".to_string(), "1".to_string()));
        env.push(("XDG_CONFIG_HOME".to_string(), "/elsewhere".to_string()));
        let mut args = vec![verb, repo.as_str()];
        args.extend_from_slice(rest);
        let run = run_adapter(&dir.path, &args, &env);
        let calls = fake_calls(&dir.path);
        assert_eq!(calls.len(), 1, "{verb}: {run:?} {calls:?}");
        let expected = (format!("{}/.config", side_path(&dir.path, "home")), "<unset>", "<unset>");
        let actual = (calls[0].xdg.clone(), calls[0].session.as_str(), calls[0].tokens.as_str());
        assert_eq!(actual, expected, "{verb}: {calls:?}");
        let written = fs::read_to_string(dir.path.join("home/.config/ccting/config.toml")).ok();
        assert_eq!(written.as_deref(), config, "{verb}: the off switch");
    }
}

fn side_launch_gives_ting_the_sandbox_config_and_no_session() {
    let dir = TestDir::new("session-launch");
    dir.write("tessera", "");
    let home = dir.path.join("home").display().to_string();
    let input = serde_json::json!({
        "PARITY_STATE": "/parity-launch/state",
        "PARITY_HOME": home,
        "PARITY_FORK": "/parity-launch/fork",
        "TESSERA_BIN": dir.path.join("tessera").display().to_string(),
        "CODETEAM_SESSION": "leak",
        "CCTING_TOKENS_SAVED": "1",
    });
    let script = format!(
        "import {{ side_launch }} from '{}/tool/side_launch.mjs';\n\
         console.log(JSON.stringify(side_launch(process.argv[1], JSON.parse(process.argv[2])).env));",
        parity_dir()
    );
    let xdg = format!("{home}/.config");
    // The fork passes the caller's CODETEAM_SESSION through and sets no XDG_CONFIG_HOME.
    let rows = [("ting", None, Some(xdg.as_str())), ("fork", Some("leak"), None)];
    for (side, session, config) in rows {
        let out = Command::new("node")
            .args(["--input-type=module", "-e", &script, side, &input.to_string()])
            .output()
            .unwrap();
        assert!(out.status.success(), "{side}: {}", String::from_utf8_lossy(&out.stderr));
        let env: Value = serde_json::from_slice(&out.stdout).unwrap();
        let actual = (env.get("CODETEAM_SESSION").and_then(Value::as_str), env.get("XDG_CONFIG_HOME").and_then(Value::as_str));
        assert_eq!(actual, (session, config), "{side}: {env}");
        if side == "ting" {
            for key in ["CODETEAM_SESSION", "CCTING_TOKENS_SAVED"] {
                assert!(env.as_object().unwrap().get(key).is_none(), "ting keeps {key}: {env}");
            }
        }
    }
}

fn make_side_dirs_writes_the_off_switch_for_ting_only() {
    // The off switch's file and line, from server spec rules 27 and 30.
    let rows = [("tessera", Some("savings_line = false\n")), ("fork", None)];
    for (side, expected) in rows {
        let dir = TestDir::new(&format!("session-dirs-{side}"));
        let run = dir.path.join("run");
        fs::create_dir_all(&run).unwrap();
        let out = Command::new("sh")
            .args(["-c", ". \"$PARITY_DIR/bin/lib.sh\" && side_env \"$1\" && make_side_dirs", "sh"])
            .arg(&run)
            .env_clear()
            .env("PATH", std::env::var("PATH").unwrap_or_default())
            .env("PARITY_DIR", parity_dir())
            .env("PARITY_WORK", dir.path.join("work"))
            .env("SIDE", side)
            .output()
            .unwrap();
        assert!(out.status.success(), "{side}: {}", String::from_utf8_lossy(&out.stderr));
        let home = run.join("home");
        assert!(home.is_dir() && run.join("state").is_dir(), "{side}: the run's home and state dir");
        let config = fs::read_to_string(home.join(".config/ccting/config.toml")).ok();
        assert_eq!(config.as_deref(), expected, "{side}");
        assert_eq!(home.join(".config").exists(), expected.is_some(), "{side}: {}/.config", home.display());
    }
}

case_table! {
    every_adapter_child_runs_with_the_sandbox_config_and_no_session,
    side_launch_gives_ting_the_sandbox_config_and_no_session,
    make_side_dirs_writes_the_off_switch_for_ting_only,
}
