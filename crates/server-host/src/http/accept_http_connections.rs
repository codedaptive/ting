use super::{serve_http_connection, HttpShared};
use crate::daemon::{listener_ready, lock_ignoring_poison, ACCEPT_RETRY};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub fn accept_http_connections(
    listener: TcpListener,
    shared: Arc<HttpShared>,
    connections: Arc<Mutex<HashMap<u64, TcpStream>>>,
    stopping: Arc<AtomicBool>,
) {
    if listener.set_nonblocking(true).is_err() {
        return;
    }
    let mut next = 0u64;
    while !stopping.load(Ordering::SeqCst) {
        if !listener_ready(&listener, &stopping) {
            continue;
        }
        let Some(stream) = accept_stream(&listener, &stopping) else {
            continue;
        };
        let Ok(handle) = stream.try_clone() else {
            continue;
        };
        next += 1;
        let id = next;
        {
            let mut connections = lock_ignoring_poison(&connections);
            connections.insert(id, handle);
            shared.sessions.activity.fetch_add(1, Ordering::SeqCst);
        }
        let (shared, connections) = (shared.clone(), connections.clone());
        std::thread::spawn(move || {
            let _ = serve_http_connection(stream, &shared);
            let mut connections = lock_ignoring_poison(&connections);
            connections.remove(&id);
            shared.sessions.activity.fetch_add(1, Ordering::SeqCst);
        });
    }
}

fn accept_stream(listener: &TcpListener, stopping: &AtomicBool) -> Option<TcpStream> {
    let stream = listener.accept();
    if stopping.load(Ordering::SeqCst) {
        return None;
    }
    match stream {
        Ok((stream, _)) => {
            stream.set_nonblocking(false).ok()?;
            Some(stream)
        }
        Err(error) if error.kind() == ErrorKind::WouldBlock => None,
        Err(_) => {
            std::thread::sleep(ACCEPT_RETRY);
            None
        }
    }
}
