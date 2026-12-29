use super::Unread;
use serde_json::{json, Value};

pub fn unread_id_answer(query: &str, file: &str, kind: Unread) -> Value {
    json!({"id": query, "file": file, "hash": null, "not_indexed": kind.reason()})
}
