//! The calls the fake TESSERA_BIN logged, in order; none when it was never run.
use std::fs;
use std::path::Path;

use super::fake_call::FakeCall;

pub fn fake_calls(root: &Path) -> Vec<FakeCall> {
    let log = fs::read_to_string(root.join("fake/log")).unwrap_or_default();
    log.split("--- call\n")
        .filter(|record| !record.is_empty())
        .map(|record| {
            let mut call = FakeCall {
                cwd: String::new(),
                home: String::new(),
                state: String::new(),
                idle: String::new(),
                delay: String::new(),
                grace: String::new(),
                xdg: String::new(),
                session: String::new(),
                tokens: String::new(),
                args: vec![],
            };
            for line in record.lines() {
                let (key, value) = line.split_once('=').unwrap_or((line, ""));
                match key {
                    "cwd" => call.cwd = value.to_string(),
                    "home" => call.home = value.to_string(),
                    "state" => call.state = value.to_string(),
                    "idle" => call.idle = value.to_string(),
                    "delay" => call.delay = value.to_string(),
                    "grace" => call.grace = value.to_string(),
                    "xdg" => call.xdg = value.to_string(),
                    "session" => call.session = value.to_string(),
                    "tokens" => call.tokens = value.to_string(),
                    _ => call.args.push(value.to_string()),
                }
            }
            call
        })
        .collect()
}
