// codechi:test rit
use super::reply_refs::reply_refs;
use ::resolve_base::test_support::node;
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

fn route() -> Node {
    node("route:src/app.ts:1:GET:/x", NodeKind::Route, "GET /x", "src/app.ts::GET:/x", "src/app.ts", Language::Typescript, 1)
}

/// `(name, line, column)` of each reply reference in the whole of `content`, with no comments to blank.
fn replies(content: &str) -> Vec<(String, u32, u32)> {
    reply_refs(content, content, 0..content.len(), &route()).into_iter().map(|r| (r.reference_name, r.line, r.column)).collect()
}

// Fork express.ts:92: the receivers are res, response, reply, rep and ctx, each a whole word.
#[test]
fn zut_each_reply_receiver_and_no_other() {
    let found = replies("res.send(1); response.send(1); reply.send(1); rep.send(1); ctx.throw(1); req.send(1); myres.send(1);");
    assert_eq!(found, [
        ("res.send".to_string(), 1, 0),
        ("response.send".to_string(), 1, 13),
        ("reply.send".to_string(), 1, 31),
        ("rep.send".to_string(), 1, 46),
        ("ctx.throw".to_string(), 1, 59),
    ]);
}

// Fork express.ts:92: a chain of calls with flat arguments names its last method.
#[test]
fn zut_chain_names_its_last_method() {
    let found = replies("res.status(404).json({}); res.set('a', 1).status(200).send(x);");
    assert_eq!(found, [("res.json".to_string(), 1, 0), ("res.send".to_string(), 1, 26)]);
}

// Fork express.ts:104-105: the line counts newlines in the whole text, the column restarts after the last one, and
// only the body is searched.
#[test]
fn zut_line_and_column_of_a_call_in_the_body() {
    let content = "res.end();\na();\n{ res.json(1); }";
    let refs = reply_refs(content, content, 11..content.len(), &route());
    assert_eq!(refs.iter().map(|r| (r.reference_name.as_str(), r.line, r.column)).collect::<Vec<_>>(), [("res.json", 3, 2)]);
}

// Fork express.ts:105: the column is in UTF-16 units; '🙂' is two units (four bytes), 'é' one (two bytes).
#[test]
fn zut_column_counts_utf16_units_of_a_string_before_the_call() {
    assert_eq!(replies("'🙂é'; res.json(1)"), [("res.json".to_string(), 1, 7)]);
}

// Fork express.ts:105: the column is measured on the original content, where a blanked comment's '🙂' is two units,
// not on `safe`, where it is four spaces.
#[test]
fn zut_column_is_measured_on_content_not_safe() {
    let content = "/*🙂*/res.json(1)";
    let safe = "/*    */res.json(1)";
    let refs = reply_refs(content, safe, 0..safe.len(), &route());
    assert_eq!(refs.iter().map(|r| (r.line, r.column)).collect::<Vec<_>>(), [(1, 6)]);
}

// Fork express.ts:100-110: a `Calls` reference from the route's id, in the route's file and language.
#[test]
fn zut_reference_is_a_call_from_the_route() {
    let refs = reply_refs("res.json(1)", "res.json(1)", 0..11, &route());
    assert_eq!(refs.len(), 1);
    let r = &refs[0];
    assert_eq!(r.from_node_id, "route:src/app.ts:1:GET:/x");
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls));
    assert_eq!(r.file_path, "src/app.ts");
    assert_eq!(r.language, Language::Typescript);
    assert_eq!((r.candidates.is_none(), r.row_id.is_none(), r.name_tail.is_none()), (true, true, true));
}
