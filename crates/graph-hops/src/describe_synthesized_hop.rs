//! `describe_synthesized_hop`: the one wording of a synthesized hop.

use serde_json::Value;

use ::shared_model::Edge;
use ::shared_model::Provenance;

use super::js_value::{js_string, js_truthy};
use super::synthesized_hop::SynthesizedHop;

/// How a synthesized edge reads; `None` for an ordinary static edge (provenance other than `heuristic`, or no
/// string `synthesizedBy`). A synthesizer not named here still reads as dynamic dispatch, by its own name with
/// hyphens as spaces, never as a bare call. Metadata values are read as JavaScript reads them (`js_value`).
pub fn describe_synthesized_hop(edge: Option<&Edge>) -> Option<SynthesizedHop> {
    let edge = edge?;
    if edge.provenance != Some(Provenance::Heuristic) {
        return None;
    }
    let m = edge.metadata.as_ref()?;
    let Some(Value::String(by)) = m.get("synthesizedBy") else {
        return None;
    };
    let get = |key: &str| m.get(key);
    let registered_at = match get("registeredAt") {
        Some(Value::String(at)) => Some(at.clone()),
        _ => None,
    };
    let hop = |summary: String, detail: &str| SynthesizedHop {
        summary,
        detail: detail.to_string(),
        registered_at: registered_at.clone(),
    };
    let quoted = |key: &str, otherwise: &str| {
        if js_truthy(get(key)) {
            format!("`{}`", js_string(get(key)))
        } else {
            otherwise.to_string()
        }
    };
    let or_default = |key: &str, fallback: &str| match get(key) {
        None | Some(Value::Null) => fallback.to_string(),
        value => js_string(value),
    };
    let when = |key: &str, text: &dyn Fn(String) -> String, otherwise: &str| {
        if js_truthy(get(key)) {
            text(js_string(get(key)))
        } else {
            otherwise.to_string()
        }
    };
    Some(match by.as_str() {
        "callback" => hop(format!("callback via {}", quoted("via", "a registrar")), ""),
        "http-client" => {
            let request = format!("{} {}", or_default("method", "GET"), or_default("href", ""));
            hop(
                format!("HTTP {}", request.trim()),
                " — the client's call onto its own route",
            )
        }
        "queue-job" => {
            let detail = when("queue", &|q| format!(" on `{q}`"), "");
            hop(format!("queue job {}", quoted("event", "a job")), &detail)
        }
        "event-bus" => {
            let socket = matches!(get("channel"), Some(Value::String(c)) if c == "socket");
            let what = if socket {
                "socket message"
            } else {
                "bus event"
            };
            let direction = match get("tier") {
                Some(Value::String(t)) if t == "client→server" => " → server",
                Some(Value::String(t)) if t == "server→client" => " → client",
                _ => "",
            };
            hop(format!("{what} {}", quoted("event", "an event")), direction)
        }
        "event-emitter" => hop(format!("event {}", quoted("event", "an event")), ""),
        "react-render" => hop("React re-render via setState".to_string(), ""),
        "jsx-render" => hop(
            format!(
                "renders {}",
                when("via", &|v| format!("<{v}>"), "a child component")
            ),
            "",
        ),
        "vue-handler" => hop(
            format!(
                "Vue {} handler",
                when("event", &|e| format!("@{e}"), "a template event")
            ),
            "",
        ),
        "interface-impl" => match get("promotedInto") {
            // Go: the implementing struct gets the method from a type it embeds.
            Some(Value::String(into)) => {
                hop(format!("interface → method promoted into {into}"), "")
            }
            _ => hop("interface → impl".to_string(), ""),
        },
        "closure-collection" => hop(
            format!("runs {} handlers", quoted("field", "a collection")),
            "",
        ),
        "fn-pointer-dispatch" => hop(format!("fn-pointer {}", when("via", &|v| v, "")), ""),
        "goframe-route" => hop(format!("GoFrame route {}", when("route", &|r| r, "")), ""),
        // Go: a call through a struct field holding a function; `via` is the field it was copied from.
        "go-func-field" => {
            let from = when("via", &|v| format!(" (set from `{v}`)"), "");
            hop(
                format!("func field {}{from}", quoted("field", "a func field")),
                "",
            )
        }
        other => hop(other.replace('-', " "), ""),
    })
}
