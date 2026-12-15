use super::{env_for, run};
use project_fake::open_fake_project;
use ::server_core_projects::projects::OpenProjects;
use ::server_core_tools::protocol::ToolRegistry;
use ::server_host_daemon::daemon::Daemon;
use ::server_host_proxy::daemon::ServerPaths;
use ::server_host_session::engine::Engine;
use ::server_host_transport::http::{read_http_request, write_http_response, HttpResponse};
use ::shared::test_repo::TempDir;
use std::io::BufReader;
use std::net::{TcpListener, TcpStream};

/// A port on 127.0.0.1 whose one connection `answer` takes, on a thread joined by the returned handle.
fn answered_port(answer: fn(TcpStream)) -> (u16, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    (port, std::thread::spawn(move || answer(listener.accept().unwrap().0)))
}

fn answer_with_pid(stream: TcpStream, pid: u32) {
    // A hang guard, not a timing budget.
    stream.set_read_timeout(Some(std::time::Duration::from_secs(60))).unwrap();
    read_http_request(&mut BufReader::new(stream.try_clone().unwrap())).unwrap();
    let response = HttpResponse {
        status: 405,
        headers: vec![("Ccting-Server-Pid".into(), pid.to_string())],
        body: Vec::new(),
    };
    write_http_response(&mut &stream, &response).unwrap();
}

#[test]
fn zit_the_http_line_says_who_serves_the_recorded_port() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let tmp = TempDir::new("daemon-cmd-http");
    let paths = ServerPaths::for_state_dir(&::server_host_proxy::daemon::TING, &tmp.path).unwrap();
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    let daemon = Daemon::start(&paths, engine, "1.2.3", None).unwrap();
    let free = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let (closer, closed) = answered_port(drop);
    let (impostor, answered) = answered_port(|s| answer_with_pid(s, std::process::id() + 1));
    let silent_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let silent = silent_listener.local_addr().unwrap().port();
    let held = |port: u16| format!("http: port {port} is held by another program; sessions use the socket");
    let rows = [
        ("no record", None, None, "http: no port recorded".to_string()),
        ("nothing listens", Some(free), None, format!("http: not listening on port {free}")),
        ("closes without answering", Some(closer), Some(closed), held(closer)),
        ("another server's pid", Some(impostor), Some(answered), held(impostor)),
        ("never answers", Some(silent), None, held(silent)),
    ];
    for (case, port, answering, expected) in rows {
        let _ = std::fs::remove_file(&paths.http_port_file);
        if let Some(port) = port {
            std::fs::write(&paths.http_port_file, port.to_string()).unwrap();
        }
        let (code, out, _) = run(&[], &env_for(&tmp.path));
        assert_eq!(code, 0, "{case}");
        assert_eq!(out.lines().nth(2), Some(expected.as_str()), "{case}: {out}");
        if let Some(thread) = answering {
            thread.join().unwrap();
        }
    }
    daemon.stop();
}
