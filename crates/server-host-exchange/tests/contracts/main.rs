use serde_json::{json, Value};
use server_host_exchange::{exchange, index_write_reply, routed_write_result, sync_reply_answer};
use cli_request_api::ControlFailure;
use std::path::Path;

#[test]
fn progress_arrives_in_order_before_the_matching_reply() {
    let input = r#"{"id":"other","result":{}}
{"method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":{"phase":"scanning","current":1,"total":0}}}}
{"method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":null}}}
{"method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":{"phase":"parsing","current":1,"total":2}}}}
{"jsonrpc":"2.0","id":"index","result":{"routed":true,"result":{"success":true}}}
"#;
    let mut output = Vec::new();
    let mut phases = Vec::new();
    let params = json!({"op":"index","root":"/r","folder":".custom","quiet":true});
    let reply =
        exchange(input.as_bytes(), &mut output, "ccting/indexWrite", "index", params.clone(), &mut |event| {
            phases.push(json!(event)["phase"].clone());
        })
        .unwrap();
    assert_eq!(phases, ["scanning", "parsing"]);
    assert_eq!(routed_write_result(reply, "index").unwrap(), json!({"success":true}));
    assert_eq!(
        serde_json::from_slice::<Value>(&output).unwrap(),
        json!({"jsonrpc":"2.0","method":"ccting/indexWrite","id":"index","params":params})
    );
}

#[test]
fn a_named_missing_index_stays_distinct_from_an_error_or_a_broken_connection() {
    let ask =
        |line: &str| exchange(line.as_bytes(), Vec::new(), "ccting/cliCommand", "cmd", json!({}), &mut |_| {});
    assert_eq!(
        ask(r#"{"id":"cmd","error":{"data":{"errorName":"notInitialized"}}}"#),
        Err(ControlFailure::NotInitialized)
    );
    assert_eq!(
        ask(r#"{"id":"cmd","error":{"message":"refused"}}"#),
        Err(ControlFailure::Failed("refused".into()))
    );
    for input in ["", "bad json\n{\"id\":\"cmd\",\"result\":true}"] {
        assert!(matches!(ask(input), Err(ControlFailure::Failed(reason)) if reason.contains("closed")));
    }
}

#[test]
fn a_seed_sends_a_control_hello_and_the_requested_folder_before_waiting_for_its_own_id() {
    let input = b"{\"id\":\"other\"}\n{\"id\":\"seed\",\"result\":{\"routed\":false}}\n";
    for folder in [None, Some(".custom")] {
        let mut output = Vec::new();
        let reply = index_write_reply(&input[..], &mut output, "seed", Path::new("/r"), folder).unwrap();
        assert_eq!(reply["result"]["routed"], false);
        let messages: Vec<Value> =
            String::from_utf8(output).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0], json!({"ccting_client":1,"control":1,"pid":std::process::id(),"hostPid":null}));
        assert_eq!(messages[1]["method"], "ccting/indexWrite");
        assert_eq!(messages[1]["params"].get("folder").cloned(), folder.map(Value::from));
    }
}

#[test]
fn refused_writes_keep_the_reason_and_a_routed_sync_requires_a_sync_answer() {
    let refusal = json!({"routed":false,"reason":"builder stopped"});
    let err = ControlFailure::Failed("builder stopped".into());
    assert_eq!(routed_write_result(refusal.clone(), "init").unwrap_err(), err);
    assert_eq!(sync_reply_answer(refusal).unwrap_err(), err);
    assert!(sync_reply_answer(json!({"routed":true,"result":{"filesChanged":2}})).is_err());
}
