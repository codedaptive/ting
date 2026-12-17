// codechi:test zit
//! `describe_synthesized_hop`: synthesized-hop.test.ts `describeSynthesizedHop`, plus the JavaScript value rules.

use serde_json::{json, Value};

use ::shared::EdgeKind;
use ::shared::Provenance;
use crate::graph::synthesized_hop::describe_synthesized_hop;
use crate::graph::synthesized_hop::SynthesizedHop;
use crate::graph::test_support::edge;
use crate::graph::test_support::synthesized_edge;

const AT: &str = "src/wire.ts:7";

fn hop_of(metadata: Value) -> Option<SynthesizedHop> {
    let mut meta = json!({ "registeredAt": AT });
    meta.as_object_mut()
        .unwrap()
        .extend(metadata.as_object().unwrap().clone());
    describe_synthesized_hop(Some(&synthesized_edge("a", "b", EdgeKind::Calls, meta)))
}

fn reads(metadata: Value, summary: &str, detail: &str) {
    let want = SynthesizedHop {
        summary: summary.into(),
        detail: detail.into(),
        registered_at: Some(AT.into()),
    };
    assert_eq!(hop_of(metadata.clone()), Some(want), "{metadata}");
}

#[test]
fn each_synthesizer_reads_as_its_mechanism() {
    reads(
        json!({"synthesizedBy": "interface-impl", "via": "handle"}),
        "interface → impl",
        "",
    );
    reads(
        json!({"synthesizedBy": "interface-impl", "via": "Report", "promotedInto": "scrapeLoop"}),
        "interface → method promoted into scrapeLoop",
        "",
    );
    reads(
        json!({"synthesizedBy": "closure-collection", "field": "validators"}),
        "runs `validators` handlers",
        "",
    );
    reads(
        json!({"synthesizedBy": "cpp-override", "via": "Run"}),
        "cpp override",
        "",
    );
    reads(
        json!({"synthesizedBy": "redux-thunk", "via": "fetchUser"}),
        "redux thunk",
        "",
    );
    reads(
        json!({"synthesizedBy": "gin-middleware-chain", "via": "Auth"}),
        "gin middleware chain",
        "",
    );
    reads(
        json!({"synthesizedBy": "event-bus", "channel": "event", "event": "user.created"}),
        "bus event `user.created`",
        "",
    );
    reads(
        json!({"synthesizedBy": "go-func-field", "field": "Lexer.state"}),
        "func field `Lexer.state`",
        "",
    );
    reads(
        json!({"synthesizedBy": "go-func-field", "field": "Discovery.refreshf", "via": "Options.RefreshF"}),
        "func field `Discovery.refreshf` (set from `Options.RefreshF`)",
        "",
    );
    reads(
        json!({"synthesizedBy": "queue-job", "event": "send-email", "queue": "emails"}),
        "queue job `send-email`",
        " on `emails`",
    );
    reads(
        json!({"synthesizedBy": "event-bus", "channel": "socket", "event": "chat", "tier": "client→server"}),
        "socket message `chat`",
        " → server",
    );
    reads(
        json!({"synthesizedBy": "http-client", "method": "POST", "href": "/api/users"}),
        "HTTP POST /api/users",
        " — the client's call onto its own route",
    );
}

#[test]
fn the_rest_of_the_table() {
    reads(
        json!({"synthesizedBy": "callback", "via": "subscribe"}),
        "callback via `subscribe`",
        "",
    );
    reads(
        json!({"synthesizedBy": "callback"}),
        "callback via a registrar",
        "",
    );
    reads(
        json!({"synthesizedBy": "event-emitter", "event": "ready"}),
        "event `ready`",
        "",
    );
    reads(
        json!({"synthesizedBy": "react-render"}),
        "React re-render via setState",
        "",
    );
    reads(
        json!({"synthesizedBy": "jsx-render", "via": "Row"}),
        "renders <Row>",
        "",
    );
    reads(
        json!({"synthesizedBy": "jsx-render"}),
        "renders a child component",
        "",
    );
    reads(
        json!({"synthesizedBy": "vue-handler", "event": "click"}),
        "Vue @click handler",
        "",
    );
    reads(
        json!({"synthesizedBy": "vue-handler"}),
        "Vue a template event handler",
        "",
    );
    reads(
        json!({"synthesizedBy": "fn-pointer-dispatch"}),
        "fn-pointer ",
        "",
    );
    reads(
        json!({"synthesizedBy": "goframe-route", "route": "/x"}),
        "GoFrame route /x",
        "",
    );
    reads(
        json!({"synthesizedBy": "http-client"}),
        "HTTP GET",
        " — the client's call onto its own route",
    );
    reads(
        json!({"synthesizedBy": "event-bus", "tier": "server→client"}),
        "bus event an event",
        " → client",
    );
}

#[test]
fn values_read_as_javascript_reads_them() {
    // Falsy values take the fallback; numbers and booleans print as String() prints them.
    reads(
        json!({"synthesizedBy": "callback", "via": ""}),
        "callback via a registrar",
        "",
    );
    reads(
        json!({"synthesizedBy": "callback", "via": 0}),
        "callback via a registrar",
        "",
    );
    reads(
        json!({"synthesizedBy": "callback", "via": null}),
        "callback via a registrar",
        "",
    );
    reads(
        json!({"synthesizedBy": "callback", "via": false}),
        "callback via a registrar",
        "",
    );
    reads(
        json!({"synthesizedBy": "callback", "via": 3.0}),
        "callback via `3`",
        "",
    );
    reads(
        json!({"synthesizedBy": "callback", "via": 0.5}),
        "callback via `0.5`",
        "",
    );
    reads(
        json!({"synthesizedBy": "callback", "via": true}),
        "callback via `true`",
        "",
    );
    // `??` keeps a falsy non-null value.
    reads(
        json!({"synthesizedBy": "http-client", "method": 0}),
        "HTTP 0",
        " — the client's call onto its own route",
    );
}

#[test]
fn is_none_for_a_static_edge_and_for_a_heuristic_edge_no_synthesizer_made() {
    let mut parsed = edge("a", "b", EdgeKind::Calls, None);
    parsed.provenance = Some(Provenance::TreeSitter);
    assert_eq!(describe_synthesized_hop(Some(&parsed)), None);
    let mut no_provenance = synthesized_edge(
        "a",
        "b",
        EdgeKind::Calls,
        json!({"synthesizedBy": "callback", "via": "on"}),
    );
    no_provenance.provenance = None;
    assert_eq!(describe_synthesized_hop(Some(&no_provenance)), None);
    assert_eq!(hop_of(json!({"confidence": 0.5})), None);
    assert_eq!(hop_of(json!({"synthesizedBy": 7})), None);
    assert_eq!(describe_synthesized_hop(None), None);
}

#[test]
fn registered_at_is_kept_only_when_it_is_a_string() {
    let e = synthesized_edge(
        "a",
        "b",
        EdgeKind::Calls,
        json!({"synthesizedBy": "react-render", "registeredAt": 4}),
    );
    assert_eq!(
        describe_synthesized_hop(Some(&e)).unwrap().registered_at,
        None
    );
}
