// codechi:test zit
//! Real loopback TCP: the probe's contract is what answers on the port.

use ::server_host::http::{probe_http_server, read_http_request, write_http_response, HttpProbe, HttpRequest, HttpResponse};
use std::io::{BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::JoinHandle;
use std::time::Duration;

// A hang guard, not a timing budget.
const HANG_GUARD: Duration = Duration::from_secs(60);

/// One connection on a fresh port, answered by `answer` once its request is read; returns the request read.
fn serve_once(answer: fn(&TcpStream)) -> (u16, JoinHandle<Option<HttpRequest>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(HANG_GUARD)).unwrap();
        let received = read_http_request(&mut BufReader::new(stream.try_clone().unwrap())).ok().flatten();
        answer(&stream);
        received
    });
    (port, server)
}

fn reply(stream: &TcpStream, headers: &[(&str, &str)]) {
    let response = HttpResponse {
        status: 405,
        headers: headers.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect(),
        body: Vec::new(),
    };
    write_http_response(&mut &*stream, &response).unwrap();
}

#[test]
fn zit_the_probe_tells_this_server_from_another_program_and_from_nothing() {
    let cases: [(&str, fn(&TcpStream), HttpProbe); 4] = [
        ("a pid header", |s| reply(s, &[("Ccting-Server-Pid", "77")]), HttpProbe::Serves { pid: 77 }),
        ("no pid header", |s| reply(s, &[]), HttpProbe::Other),
        ("a pid that is not a number", |s| reply(s, &[("Ccting-Server-Pid", "x")]), HttpProbe::Other),
        ("not HTTP", |mut s| s.write_all(b"SSH-2.0-OpenSSH\r\n").unwrap(), HttpProbe::Other),
    ];
    for (case, answer, expected) in cases {
        let (port, server) = serve_once(answer);
        assert_eq!(probe_http_server(port), expected, "{case}");
        let received = server.join().unwrap().unwrap();
        assert_eq!((received.method.as_str(), received.path.as_str()), ("GET", "/mcp"), "{case}");
    }
    let free = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);
    assert_eq!(probe_http_server(port), HttpProbe::Nothing);
}
