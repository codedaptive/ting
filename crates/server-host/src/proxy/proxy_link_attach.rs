use super::ping_server_while_waiting::ping_server_while_waiting;
use super::{is_ping_id, link_send, LinkStatus, PingClock, ProxyLink};
use crate::local_ipc::LocalStream;
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Instant;

impl ProxyLink {
    pub fn attach(self: &Arc<Self>, stream: LocalStream, replay_init: bool) {
        let (reader, writer) = match (stream.try_clone(), stream.try_clone()) {
            (Ok(reader), Ok(writer)) => (reader, writer),
            (Err(e), _) | (_, Err(e)) => {
                self.fail(&format!("cannot use the connection to the Ting server ({e})."));
                return;
            }
        };
        let generation = {
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if state.closed {
                let _ = stream.shutdown(std::net::Shutdown::Both);
                return;
            }
            let (to_server, lines) = channel::<String>();
            std::thread::spawn(move || write_lines(writer, lines));
            if let LinkStatus::Ready(old, _) = &state.status {
                let _ = old.shutdown(std::net::Shutdown::Both);
            }
            state.status = LinkStatus::Ready(stream, to_server);
            if let (true, Some(init)) = (replay_init, state.init_line.clone()) {
                link_send(&mut state, init);
            }
            for line in std::mem::take(&mut state.pending) {
                link_send(&mut state, line);
            }
            let mut ping = self.ping.lock().unwrap_or_else(|e| e.into_inner());
            ping.0 += 1;
            ping.1 = PingClock::new(ping.1.every, Instant::now());
            self.changed.notify_all();
            ping.0
        };
        let waiting = self.clone();
        std::thread::spawn(move || ping_server_while_waiting(&waiting, generation));
        let link = self.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(reader).lines() {
                let Ok(line) = line else { break };
                if !link.settle(generation, &line) || line.trim().is_empty() {
                    continue;
                }
                link.write_line(&line);
            }
            let state = link.state.lock().unwrap_or_else(|e| e.into_inner());
            if matches!(state.status, LinkStatus::Ready(..))
                && link.ping.lock().unwrap_or_else(|e| e.into_inner()).0 == generation
            {
                link.fail_locked(
                    state,
                    "the connection to the Ting server closed (it stopped or crashed).",
                );
            }
        });
    }

    fn settle(&self, generation: u64, line: &str) -> bool {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let mut ping = self.ping.lock().unwrap_or_else(|e| e.into_inner());
        if ping.0 != generation || !matches!(state.status, LinkStatus::Ready(..)) {
            return false;
        }
        ping.1.heard(Instant::now());
        drop(ping);
        let Ok(reply) = serde_json::from_str::<Value>(line) else {
            return true;
        };
        let (Some(id), true) = (
            reply.get("id"),
            reply.get("result").or(reply.get("error")).is_some(),
        ) else {
            return true;
        };
        if is_ping_id(id) {
            return false;
        }
        state.inflight.retain(|(pending, _)| pending != id);
        state.init_id.as_ref() != Some(id)
    }
}

fn write_lines(mut writer: LocalStream, lines: Receiver<String>) {
    for line in lines {
        if writer
            .write_all(line.as_bytes())
            .and_then(|_| writer.write_all(b"\n"))
            .is_err()
        {
            return;
        }
    }
}
