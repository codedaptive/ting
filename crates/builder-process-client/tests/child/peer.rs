//! Run the same integration binary as a small JSON-lines peer for the client.
use builder_process_client::BuilderClientOptions;
use serde_json::{json, Value};
use std::{env, io::BufRead, process, time::Duration};

pub fn options(scenario: &str) -> BuilderClientOptions {
    if env::var("TING_TEST_PEER").as_deref() == Ok(scenario) {
        serve(scenario);
        process::exit(0);
    }
    let mut opts = BuilderClientOptions::new(env::current_exe().unwrap());
    let name = std::thread::current().name().unwrap().to_owned();
    opts.args = vec!["--exact".into(), name.into(), "--nocapture".into()];
    opts.envs.push(("TING_TEST_PEER".into(), scenario.into()));
    opts.timings.restart_min = Duration::from_millis(10);
    opts.timings.ensure_timeout = Duration::from_secs(5);
    opts
}

fn serve(scenario: &str) {
    let first = scenario == "restart" && std::fs::create_dir(env::var_os("STAGE").unwrap()).is_ok();
    // End the test harness's status line before sending the first message.
    println!("\n{}", json!({"op":"ready","pid":process::id()}));
    for line in std::io::stdin().lock().lines() {
        let request: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let id = request["id"].as_u64().unwrap();
        let result = match scenario {
            "restart" if first => match id {
                1 => json!({"kind":"ready","root":"/held"}),
                2 => json!({"kind":"building","root":"/building"}),
                _ => return,
            },
            "restart" => {
                let message = if request["projectPath"] == "/held" && request["folder"] == "alt" {
                    "held-replayed"
                } else if request["projectPath"] == "/building/src"
                    && request["anchorRoot"] == "/anchor"
                    && request["folder"] == "other"
                {
                    "build-replayed"
                } else {
                    "unexpected"
                };
                println!("{}", json!({"id":id,"ok":false,"error":message}));
                continue;
            }
            "release" => {
                let state = json!({"root":"/r","watching":true,"recovering":false,"pendingFiles":[]});
                if id == 1 {
                    println!("{}", json!({"op":"freshness","state":state}));
                }
                let mut named = state;
                if id == 1 {
                    named["pendingFiles"] = json!(["a.rs"]);
                }
                println!("{}", json!({"op":"freshness","folder":"alt","state":named}));
                json!({"kind":"ready","root":"/r"})
            }
            "progress" => {
                for (request, phase, current) in [(id, "scanning", 1), (id + 8, "parsing", 2), (id, "storing", 3)] {
                    let progress = json!({"phase":phase,"current":current,"total":4});
                    println!("{}", json!({"op":"progress","request":request,"progress":progress}));
                }
                json!({"outcome":"built","build":{"success":true,"cancelled":false,"filesDiscovered":2,
                    "filesIndexed":2,"filesUnsupported":0,"filesSkipped":0,"filesErrored":0,"nodesCreated":3,
                    "edgesCreated":1,"referencesStored":0,"errors":[],"resolutionError":null,"totalMs":40.0,
                    "warnings":[]}})
            }
            "errors" => {
                let name = ["LockUnavailableError", "NotHeldError", "Error"][id as usize - 1];
                println!("{}", json!({"id":id,"ok":false,"errorName":name,"error":"details"}));
                continue;
            }
            "invalid" => json!({"removed":"false"}),
            "silent" => continue,
            _ => unreachable!(),
        };
        println!("{}", json!({"id":id,"ok":true,"result":result}));
    }
}
