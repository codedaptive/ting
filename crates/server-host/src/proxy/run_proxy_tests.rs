use super::test_out::{local_session, SharedOut};
use super::{run_proxy, ProxyLink};
#[cfg(unix)]
use super::DaemonRetry;
use serde_json::{json, Value};
use std::io::{BufReader, Write};
#[cfg(unix)]
use std::io::{BufRead, Cursor};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
#[cfg(unix)]
use std::sync::mpsc::channel;
#[cfg(unix)]
use std::sync::Mutex;
use std::time::Duration;

#[cfg(unix)]
fn lines(items: &[Value]) -> Cursor<String> {
    Cursor::new(items.iter().map(|v| format!("{v}\n")).collect())
}

fn parsed(out: &[String]) -> Vec<Value> {
    out.iter()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[cfg(unix)]
#[test]
fn the_handshake_is_local_calls_go_to_the_server_and_its_initialize_reply_is_dropped() {
    let (proxy_end, server_end) = UnixStream::pair().unwrap();
    let server = std::thread::spawn(move || {
        let mut writer = server_end.try_clone().unwrap();
        let mut seen = Vec::new();
        for line in BufReader::new(server_end).lines() {
            let message: Value = serde_json::from_str(&line.unwrap()).unwrap();
            seen.push(message["method"].clone());
            writeln!(
                writer,
                "{}",
                json!({"jsonrpc": "2.0", "id": message["id"], "result": {"from": "server"}})
            )
            .unwrap();
        }
        seen
    });
    let out = SharedOut::default();
    let link = ProxyLink::new(local_session(), Box::new(out.clone()));
    let input = lines(&[
        json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}}),
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "server/discover"}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "x"}}),
    ]);
    // The client keeps its stdin open until its call is answered; a Cursor would end at once.
    let (proxy_in, mut client_in) = std::io::pipe().unwrap();
    let running = std::thread::spawn(move || {
        let slot = Mutex::new(Some(proxy_end));
        let connect = move || slot.lock().unwrap().take().ok_or("taken".to_string());
        run_proxy(link, connect, None, BufReader::new(proxy_in))
    });
    client_in.write_all(input.get_ref().as_bytes()).unwrap();
    let got = parsed(&out.wait_lines(4));
    drop(client_in);
    running.join().unwrap().unwrap();
    assert_eq!(got[0]["result"]["serverInfo"]["name"], json!("ccting"));
    assert_eq!(got[1]["result"]["tools"], json!([]));
    assert_eq!(got[2]["error"]["code"], json!(-32601));
    assert_eq!(
        got[3],
        json!({"jsonrpc": "2.0", "id": 3, "result": {"from": "server"}})
    );
    assert_eq!(got.len(), 4, "{got:?}");
    assert_eq!(
        server.join().unwrap(),
        [json!("initialize"), json!("tools/call")]
    );
}

#[test]
fn with_no_server_each_call_is_answered_with_why_the_server_cannot_be_reached() {
    let out = SharedOut::default();
    let link = ProxyLink::new(local_session(), Box::new(out.clone()));
    let (proxy_in, mut client_in) = std::io::pipe().unwrap();
    let connect = || Err("cannot reach or start the Ting server: test.".into());
    let running =
        std::thread::spawn(move || run_proxy(link, connect, None, BufReader::new(proxy_in)));
    for line in [
        json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "explore"}}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "ccting/releaseProject", "params": {"root": "/r"}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    ] {
        writeln!(client_in, "{line}").unwrap();
    }
    let got = parsed(&out.wait_lines(3));
    drop(client_in);
    running.join().unwrap().unwrap();
    let why = json!({"code": -32603, "message": "cannot reach or start the Ting server: test."});
    assert_eq!(
        got,
        [
            json!({"jsonrpc": "2.0", "id": 1, "result": {}}),
            json!({"jsonrpc": "2.0", "id": 2, "error": why}),
            json!({"jsonrpc": "2.0", "id": 3, "error": why}),
        ]
    );
}

#[cfg(unix)]
#[test]
fn a_server_lost_mid_call_has_the_call_answered_with_the_lost_connection() {
    let (proxy_end, server_end) = UnixStream::pair().unwrap();
    let out = SharedOut::default();
    let link = ProxyLink::new(local_session(), Box::new(out.clone()));
    let (proxy_in, mut client_in) = std::io::pipe().unwrap();
    let running = std::thread::spawn(move || {
        let slot = Mutex::new(Some(proxy_end));
        let connect = move || slot.lock().unwrap().take().ok_or("taken".to_string());
        run_proxy(link, connect, None, BufReader::new(proxy_in))
    });
    writeln!(
        client_in,
        "{}",
        json!({"jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": {"name": "x"}})
    )
    .unwrap();
    // The server reads the call and dies without answering.
    let mut seen = String::new();
    BufReader::new(server_end.try_clone().unwrap())
        .read_line(&mut seen)
        .unwrap();
    assert!(seen.contains("\"id\":9"), "{seen}");
    drop(server_end);
    let got = parsed(&out.wait_lines(1));
    drop(client_in);
    running.join().unwrap().unwrap();
    let lost = "the connection to the Ting server closed (it stopped or crashed).";
    assert_eq!(
        got,
        [json!({"jsonrpc": "2.0", "id": 9, "error": {"code": -32603, "message": lost}})]
    );
}

/// A server on one end of a pair: answers every request with `{"from": tag}`, reports each method it sees,
/// and closes after `answers` replies.
#[cfg(unix)]
fn fake_server(
    end: UnixStream,
    tag: &'static str,
    answers: usize,
    seen: std::sync::mpsc::Sender<Value>,
) {
    std::thread::spawn(move || {
        let mut writer = end.try_clone().unwrap();
        let mut left = answers;
        for line in BufReader::new(end).lines() {
            let message: Value = serde_json::from_str(&line.unwrap()).unwrap();
            let _ = seen.send(message["method"].clone());
            let reply = json!({"jsonrpc": "2.0", "id": message["id"], "result": {"from": tag}});
            writeln!(writer, "{reply}").unwrap();
            left -= 1;
            if left == 0 {
                return;
            }
        }
    });
}

#[cfg(unix)]
#[test]
fn a_lost_server_is_tried_again_and_a_new_one_gets_the_clients_initialize() {
    let (first_proxy, first_server) = UnixStream::pair().unwrap();
    let (second_proxy, second_server) = UnixStream::pair().unwrap();
    let (first_seen, first_methods) = channel();
    let (second_seen, second_methods) = channel();
    // The first answers the forwarded initialize and one call, then goes away.
    fake_server(first_server, "first", 2, first_seen);
    fake_server(second_server, "second", 2, second_seen);
    let streams = Mutex::new(vec![second_proxy, first_proxy]);
    let connect = move || streams.lock().unwrap().pop().ok_or("none left".to_string());
    let retry = DaemonRetry {
        base: Duration::from_millis(20),
        max: Duration::from_millis(100),
    };
    let out = SharedOut::default();
    let link = ProxyLink::new(local_session(), Box::new(out.clone()));
    let (proxy_in, mut client_in) = std::io::pipe().unwrap();
    let running =
        std::thread::spawn(move || run_proxy(link, connect, Some(retry), BufReader::new(proxy_in)));
    let init = json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}});
    let call = |id: u64| json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": "x"}});
    writeln!(client_in, "{init}\n{}", call(1)).unwrap();
    let wait = Duration::from_secs(5);
    assert_eq!(
        first_methods.recv_timeout(wait).unwrap(),
        json!("initialize")
    );
    assert_eq!(
        first_methods.recv_timeout(wait).unwrap(),
        json!("tools/call")
    );
    // The replacement is primed with the client's own initialize before anything else.
    assert_eq!(
        second_methods.recv_timeout(wait).unwrap(),
        json!("initialize")
    );
    writeln!(client_in, "{}", call(2)).unwrap();
    assert_eq!(
        second_methods.recv_timeout(wait).unwrap(),
        json!("tools/call")
    );
    let got = parsed(&out.wait_lines(3));
    drop(client_in);
    running.join().unwrap().unwrap();
    assert_eq!(got[1]["result"], json!({"from": "first"}));
    assert_eq!(got[2]["result"], json!({"from": "second"}));
    assert_eq!(got.len(), 3, "{got:?}");
}

#[cfg(unix)]
mod integration {
    use super::*;

    #[test]
    fn zit_the_relay_fails_a_waiting_call_when_the_server_stops_answering_pings() {
        use crate::proxy::{connect_with_hello_line, ServerConnect};
        use ::shared::test_repo::TempDir;
        use std::os::unix::net::UnixListener;
        use std::time::Instant;

        let tmp = TempDir::new("relay-ping");
        let path = tmp.join("s.sock");
        let listener = UnixListener::bind(&path).unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
            writeln!(stream, r#"{{"ccting":"1.2.3","pid":1,"socketPath":"/s","protocol":1}}"#).unwrap();
            let mut incoming = BufReader::new(stream.try_clone().unwrap()).lines();
            let _: Value = serde_json::from_str(&incoming.next().unwrap().unwrap()).unwrap();
            let mut seen = Vec::new();
            let mut answered_ping = false;
            for line in incoming.map_while(Result::ok) {
                let message: Value = serde_json::from_str(&line).unwrap();
                if message["method"] == "ping" && !answered_ping {
                    writeln!(stream, "{}", json!({"jsonrpc": "2.0", "id": message["id"], "result": {}})).unwrap();
                    answered_ping = true;
                }
                seen.push(message);
            }
            seen
        });
        let out = SharedOut::default();
        let link = ProxyLink::new(local_session(), Box::new(out.clone()));
        link.set_ping_every(Duration::from_millis(20));
        let (proxy_in, mut client_in) = std::io::pipe().unwrap();
        let running = std::thread::spawn(move || {
            let connect = move || {
                match connect_with_hello_line(
                    &path,
                    "1.2.3",
                    Duration::from_secs(5),
                    r#"{"ccting_client":1,"pid":77,"host_pid":null,"launch_dir":null,"focus":[],"session":"","tokens_saved":"","tools":""}"#,
                ) {
                    ServerConnect::Connected(stream) => Ok(stream),
                    _ => Err("could not connect".to_string()),
                }
            };
            run_proxy(link, connect, None, BufReader::new(proxy_in))
        });
        writeln!(client_in, "{}", json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": "x"}})).unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        while !parsed(&out.lines()).iter().any(|line| line["id"] == 7)
            && Instant::now() < deadline
        {
            std::thread::sleep(Duration::from_millis(5));
        }
        drop(client_in);
        running.join().unwrap().unwrap();
        let got = parsed(&out.lines());
        let seen = server.join().unwrap();
        assert!(got.iter().any(|line| line["id"] == 7
            && line["error"]["message"].as_str().is_some_and(|message| message.contains("stopped answering pings"))), "{got:?}");
        assert!(seen.iter().any(|line| line["method"] == "ping"
            && line["id"].as_str().is_some_and(|id| id.starts_with("ccting-ping-"))), "{seen:?}");
        assert!(got.iter().all(|line| !line["id"].as_str().is_some_and(|id| id.starts_with("ccting-ping-"))), "{got:?}");
    }

    #[test]
    fn zit_the_relay_passes_two_calls_through_without_waiting_for_the_first_reply() {
        let (proxy_end, mut server) = UnixStream::pair().unwrap();
        server
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        let out = SharedOut::default();
        let link = ProxyLink::new(local_session(), Box::new(out.clone()));
        let (proxy_in, mut client_in) = std::io::pipe().unwrap();
        let running = std::thread::spawn(move || {
            let slot = Mutex::new(Some(proxy_end));
            let connect = move || slot.lock().unwrap().take().ok_or("taken".to_string());
            run_proxy(link, connect, None, BufReader::new(proxy_in))
        });
        let requests = [
            json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}}),
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "x"}}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "y"}}),
        ];
        client_in
            .write_all(lines(&requests).get_ref().as_bytes())
            .unwrap();
        let mut incoming = BufReader::new(server.try_clone().unwrap()).lines();
        for request in requests {
            let message: Value = serde_json::from_str(&incoming.next().unwrap().unwrap()).unwrap();
            assert_eq!(message["method"], request["method"]);
            assert_eq!(message["id"], request["id"]);
            if message["method"] == "initialize" {
                writeln!(server, r#"{{"jsonrpc":"2.0","id":0,"result":{{}}}}"#).unwrap();
            }
        }
        for id in [2, 1] {
            let reply = json!({"jsonrpc": "2.0", "id": id, "result": {"from": "server"}});
            writeln!(server, "{reply}").unwrap();
        }
        let got = parsed(&out.wait_lines(3));
        drop(client_in);
        running.join().unwrap().unwrap();
        assert_eq!(got.len(), 3, "{got:?}");
        assert_eq!(
            got[1],
            json!({"jsonrpc": "2.0", "id": 2, "result": {"from": "server"}})
        );
        assert_eq!(
            got[2],
            json!({"jsonrpc": "2.0", "id": 1, "result": {"from": "server"}})
        );
    }
}

#[test]
fn replies_without_a_server_keep_the_clients_order_every_time() {
    // The connect thread fails while the client is still writing: lines queued while connecting and lines
    // routed after the failure must be answered in the order they were sent.
    for round in 0..200 {
        let out = SharedOut::default();
        let link = ProxyLink::new(local_session(), Box::new(out.clone()));
        let (proxy_in, mut client_in) = std::io::pipe().unwrap();
        let connect = || Err("none".into());
        let running =
            std::thread::spawn(move || run_proxy(link, connect, None, BufReader::new(proxy_in)));
        for id in 1..=4 {
            writeln!(
                client_in,
                "{}",
                json!({"jsonrpc": "2.0", "id": id, "method": "tools/call"})
            )
            .unwrap();
        }
        // The client keeps its stdin open until it has its replies, as a host does.
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while out.lines().len() < 4 && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_micros(100));
        }
        let replies = out.lines();
        drop(client_in);
        running.join().unwrap().unwrap();
        let ids: Vec<Value> = parsed(&replies).iter().map(|r| r["id"].clone()).collect();
        assert_eq!(
            ids,
            [json!(1), json!(2), json!(3), json!(4)],
            "round {round}"
        );
    }
}
