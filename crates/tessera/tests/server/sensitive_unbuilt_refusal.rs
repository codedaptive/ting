// codechi:test zit
#[cfg(unix)]
#[test]
fn zit_a_tool_call_on_an_unbuilt_sensitive_git_folder_answers_the_refusal() {
    use crate::cli_server::Server;
    use crate::fixture::{init_repo, TempDir};
    use serde_json::{json, Value};
    use std::io::{BufRead, BufReader, Write};
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    let home = TempDir::new("sensitive-unbuilt-home");
    let dotfiles = init_repo(&home.path.join(".config"));
    let server = Server::outside_root();
    let mut child = server.command(&dotfiles)
        .args(["serve", "--mcp"])
        .env("HOME", &home.path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let result = stdout.read_line(&mut line);
        let _ = send.send(result.map(|_| line));
    });
    let request = json!({"jsonrpc":"2.0", "id":1, "method":"tools/call", "params":{
        "name":"explore", "arguments":{"projectPath":dotfiles, "query":"x"}
    }});
    writeln!(stdin, "{request}").unwrap();
    let answer = receive.recv_timeout(Duration::from_secs(120));
    drop(stdin);
    let deadline = Instant::now() + Duration::from_secs(120);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("serve --mcp did not exit");
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    let reply: Value = serde_json::from_str(&answer.expect("MCP reply").expect("read reply")).unwrap();
    assert_eq!(reply["id"], json!(1), "{reply}");
    assert_eq!(reply["result"]["isError"], json!(true), "{reply}");
    assert_eq!(reply["result"]["content"][0]["text"],
        format!("Error: Refusing to operate on sensitive directory: {}", dotfiles.display()), "{reply}");
}
