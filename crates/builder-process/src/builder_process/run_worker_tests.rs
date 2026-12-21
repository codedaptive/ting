// codechi:test zut
use super::{run_worker, run_worker_with::serve, WorkerHooks};
use ::index::{new_index_result, IndexPhase, IndexProgress};
use serde_json::json;
use std::sync::{atomic::Ordering, mpsc, Arc};

#[test]
fn idle_eof() {
    for input in ["", "not JSON\n"] {
        assert_eq!(run_worker(input.as_bytes(), Vec::new()), 0, "{input:?}");
    }
}

#[test]
fn serve_requests() {
    let run = r#"{"type":"run","job":{"kind":"coldBuild","id":"j","root":"repo","folder":null,"dbPath":"db","busyTimeoutMs":123}}"#;
    for (extra, stopped, fits) in [
        ("", false, false),
        ("{\"type\":\"stop\"}\n", true, false),
        ("{\"type\":\"stop\"}\n{\"type\":\"fit\",\"fits\":true}\n", true, true),
    ] {
        let (tx, rx) = mpsc::channel();
        let hooks = WorkerHooks {
            before_job: Some(Arc::new(move |_, book| {
                assert_eq!(book.fit("j", 7, 9), fits);
                book.release("j");
            })),
        };
        let mut output = Vec::new();
        let code = serve(
            std::io::Cursor::new(format!("junk\n{run}\n{extra}")),
            &mut output,
            hooks,
            |_, _, _, _, progress, cancel| {
                progress(&IndexProgress { phase: IndexPhase::Parsing, current: 1, total: 3, current_file: None });
                let mut result = new_index_result(3, 0.0);
                result.cancelled = cancel.unwrap().load(Ordering::Acquire);
                Ok(result)
            },
            move || tx.send(()).unwrap(),
        );
        assert_eq!(code, 0, "{extra:?}");
        if !fits {
            assert_eq!(rx.try_recv(), Ok(()), "EOF during reservation");
        }
        let lines: Vec<serde_json::Value> = String::from_utf8(output).unwrap().lines()
            .map(|line| serde_json::from_str(line).unwrap()).collect();
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0], json!({"type":"reserve","estimate":7,"available":9}));
        assert_eq!(lines[1], json!({"type":"release"}));
        assert_eq!(lines[2], json!({"type":"progress","progress":{"phase":"parsing","current":1,"total":3}}));
        assert_eq!(lines[3]["type"], "done");
        assert_eq!(lines[3]["outcome"]["type"], "built");
        assert_eq!(lines[3]["outcome"]["result"]["answer"]["cancelled"], stopped, "{extra:?}");
    }
}
