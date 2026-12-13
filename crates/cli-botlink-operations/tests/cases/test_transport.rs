//! Test-only: a transport answering with canned replies and recording what was sent.

use cli_botlink_operations::BotTransport;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

/// Every frame sent, parsed, with its `last` flag.
pub type Sent = Rc<RefCell<Vec<(Value, bool)>>>;

/// A transport answering each send with the next of `replies` (a send past them is a failure), at the
/// endpoint `/tmp/s.sock` and build `9.9.9`.
pub fn canned(replies: Vec<Result<Option<Value>, String>>) -> (BotTransport, Sent) {
    let sent: Sent = Rc::default();
    let record = sent.clone();
    let mut replies: VecDeque<_> = replies.into();
    let transport = BotTransport {
        kind: "socket".into(),
        endpoint: Some("/tmp/s.sock".into()),
        build: Some("9.9.9".into()),
        send: Box::new(move |frame, last| {
            let parsed = serde_json::from_str(frame).unwrap_or(Value::Null);
            record.borrow_mut().push((parsed, last));
            replies.pop_front().unwrap_or(Err("no more replies".into()))
        }),
    };
    (transport, sent)
}
