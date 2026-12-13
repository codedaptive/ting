//! Runs `sh crates/tessera-parity/tests/parity/tool/tool.sh tessera <args...>` in place, from `<root>` (never the repo dir, so the adapter
//! must change directory itself), with exactly `env`. A 60 s hang guard fails the test instead of hanging the suite;
//! it is far above every bound the tests inject (evidence comes from the fake's log, not timing).
use std::fs::{self, File};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::adapter_run::AdapterRun;

pub fn run_adapter(root: &Path, args: &[&str], env: &[(String, String)]) -> AdapterRun {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool/tool.sh");
    let (out, err) = (root.join("out/stdout"), root.join("out/stderr"));
    let mut child = Command::new("sh")
        .arg(&tool)
        .arg("tessera")
        .args(args)
        .env_clear()
        .envs(env.iter().map(|(k, v)| (k, v)))
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(File::create(&out).unwrap())
        .stderr(File::create(&err).unwrap())
        .spawn()
        .expect("sh runs the adapter");
    let end = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= end {
            let _ = child.kill();
            let _ = child.wait();
            panic!("tessera {args:?} still running after the 60 s hang guard");
        }
        thread::sleep(Duration::from_millis(20));
    };
    AdapterRun {
        code: status.code().unwrap_or(-1),
        stdout: fs::read_to_string(out).unwrap(),
        stderr: fs::read_to_string(err).unwrap(),
    }
}
