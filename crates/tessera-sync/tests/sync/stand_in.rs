//! A protocol peer in this binary for the client timing, cleanup and catch-up tests.
//! A parked peer owns its working directory until the test client reaps it.

use std::io::{self, BufRead};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ::builder_process_client::{BuilderClientOptions, BuilderClientTimings};

pub const ROLE: &str = "CCTING_SYNC_TEST_PEER";

pub fn options(role: &str, root: Option<&Path>, stop_wait: Duration) -> BuilderClientOptions {
    let mut envs = vec![(ROLE.into(), role.into())];
    if let Some(root) = root {
        envs.push(("CCTING_TEST_ROOT".into(), root.as_os_str().to_owned()));
    }
    let limit = Duration::from_secs(10);
    let timings = if role == "catch-up" {
        BuilderClientTimings {
            restart_min: Duration::from_millis(1),
            restart_max: Duration::from_millis(5),
            stable_run: limit,
            up_wait: limit,
            ensure_timeout: limit,
            stop_wait,
        }
    } else {
        BuilderClientTimings { stop_wait, ..Default::default() }
    };
    BuilderClientOptions {
        program: std::env::current_exe().unwrap(),
        args: ["--exact", "features::service_lifetime", "--nocapture", "-q", "--test-threads=1"]
            .into_iter().map(Into::into).collect(),
        envs,
        timings,
        log: Arc::new(|_| {}),
    }
}

/// Report the real child PID. The catch-up peer accepts exactly the requested operation, root and timeout.
pub fn serve(role: &str) {
    if role != "catch-up" {
        std::env::set_current_dir(std::env::var_os("CCTING_TEST_ROOT").unwrap()).unwrap();
    }
    println!("{}", serde_json::json!({"op": "ready", "pid": std::process::id()}));
    let mut lines = io::stdin().lock().lines();
    match role {
        "drain" => for line in lines { line.unwrap(); },
        "park" => {
            std::fs::write("parked", std::process::id().to_string()).unwrap();
            std::thread::sleep(Duration::from_secs(60));
        }
        "catch-up" => {
            let request: serde_json::Value = serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
            assert_eq!(request["op"], "catchUpLayer");
            assert_eq!(request["root"], "/x/r");
            assert_eq!(request["timeoutMs"], 50);
            println!("{}", std::env::var("CCTING_TEST_REPLY").unwrap());
            let _ = lines.next();
        }
        _ => panic!("unexpected test peer {role}"),
    }
}
