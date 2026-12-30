use crate::codec::encode;
use crate::generated::schema::{MessageKind, MessageVisitor};

pub struct Session {
    pub outbox: Vec<Vec<u8>>,
    pub received: Vec<u8>,
    pub open: bool,
}

impl Session {
    pub fn new() -> Session {
        Session {
            outbox: Vec::new(),
            received: Vec::new(),
            open: true,
        }
    }

    fn reply(&mut self, kind: MessageKind, payload: &[u8]) {
        self.outbox.push(encode(kind, payload));
    }
}

impl MessageVisitor for Session {
    fn visit_ping(&mut self, payload: &[u8]) {
        self.reply(MessageKind::Pong, payload);
    }

    fn visit_pong(&mut self, _payload: &[u8]) {}

    fn visit_data(&mut self, payload: &[u8]) {
        self.received.extend_from_slice(payload);
        self.reply(MessageKind::Ack, &(payload.len() as u32).to_be_bytes());
    }

    fn visit_ack(&mut self, _payload: &[u8]) {}

    fn visit_close(&mut self, _payload: &[u8]) {
        self.open = false;
        self.reply(MessageKind::Close, &[]);
    }
}
