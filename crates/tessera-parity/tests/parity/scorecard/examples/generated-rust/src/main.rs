mod codec;
mod generated;
mod handlers;

use codec::{decode, encode};
use generated::schema::{dispatch, MessageKind};
use handlers::Session;

fn handle_frame(session: &mut Session, frame: &[u8]) -> bool {
    match decode(frame) {
        Some((kind, payload)) => {
            dispatch(kind, payload, session);
            true
        }
        None => false,
    }
}

fn main() {
    let mut session = Session::new();
    for name in ["ping", "data", "close"] {
        if let Some(kind) = MessageKind::from_name(name) {
            let frame = encode(kind, name.as_bytes());
            handle_frame(&mut session, &frame);
        }
    }
    for frame in &session.outbox {
        if let Some((kind, payload)) = decode(frame) {
            println!("{} {}", kind.as_str(), payload.len());
        }
    }
    println!("received {} bytes, open: {}", session.received.len(), session.open);
}
