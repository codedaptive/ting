use tool_orphans_model::test_support::FakeIo;
use tool_orphans_model::test_support::{edge, node, FakeStore};
use tool_orphans_orphaned_by::orphaned_by::find_orphaned_by;
use tool_orphans_model::FailedRef;
use tool_orphans_model::IncomingUse;
use tool_orphans_model::OrphanNode;
use tool_orphans_model::SearchHits;
use tool_orphans_model::TextHit;
use std::collections::HashMap;

/// The set member `a` (m.ts lines 1-5, with `i` at lines 2-3 inside it), the candidate `b` (m.ts 7-8), the outside
/// caller `c` (n.ts 1-2), and the class `K` (m.ts 10-20) holding its `constructor` (11-12).
fn nodes() -> Vec<OrphanNode> {
    vec![
        node("a", "a", "function", "m.ts", 1, 5, "typescript"),
        node("i", "i", "function", "m.ts", 2, 3, "typescript"),
        node("b", "b", "function", "m.ts", 7, 8, "typescript"),
        node("c", "c", "function", "n.ts", 1, 2, "typescript"),
        node("t", "test_b", "function", "m.ts", 7, 8, "typescript"),
        node("k", "K", "class", "m.ts", 10, 20, "typescript"),
        node("ctor", "constructor", "method", "m.ts", 11, 12, "typescript"),
    ]
}

fn call(source: &str, target: &str) -> IncomingUse {
    let (path, start, end) = match source {
        "a" => ("m.ts", 1, 5),
        "i" => ("m.ts", 2, 3),
        _ => ("n.ts", 1, 2),
    };
    edge(source, target, path, "m.ts", "calls", start, end)
}

fn failed(from_node: &str, language: &str) -> FailedRef {
    let (from_path, from_start, from_end) = if from_node == "a" { ("m.ts", 1, 5) } else { ("n.ts", 1, 2) };
    FailedRef { name_tail: "b".into(), reference_name: "b".into(), reference_kind: "calls".into(), language: language.into(), path: from_path.into(), line: from_start, from_node: from_node.into(), from_path: from_path.into(), from_start, from_end, from_start_column: 0, from_end_column: 80 }
}

fn mentions(lines: &[(&str, u32)]) -> Result<SearchHits, String> {
    Ok(SearchHits { hits: lines.iter().map(|&(path, line)| TextHit { path: path.into(), line, text: "b".into() }).collect(), truncated: false, unread: 0 })
}

struct Row {
    name: &'static str,
    candidates: &'static [&'static str],
    uses: Vec<IncomingUse>,
    failed: Vec<FailedRef>,
    search: Result<SearchHits, String>,
    orphaned: &'static [&'static str],
    not_run: Option<&'static str>,
}

fn row(name: &'static str, candidates: &'static [&'static str], uses: Vec<IncomingUse>, orphaned: &'static [&'static str]) -> Row {
    Row { name, candidates, uses, failed: Vec::new(), search: mentions(&[]), orphaned, not_run: None }
}

#[test]
fn zut_find_orphaned_by() {
    let rows = [
        row("used only by the set", &["b"], vec![call("a", "b")], &["b"]),
        row("also used outside the set", &["b"], vec![call("a", "b"), call("c", "b")], &[]),
        row("used from a symbol inside a member's lines", &["b"], vec![call("i", "b")], &["b"]),
        row("inside the set itself", &["i"], vec![call("a", "i")], &[]),
        row("no counted use", &["b"], vec![], &[]),
        row("a test", &["t"], vec![call("a", "t")], &[]),
        row("constructor of a type used outside the set", &["ctor"], vec![call("a", "ctor"), call("c", "k")], &[]),
        row("constructor of a type used only by the set", &["ctor"], vec![call("a", "ctor"), call("a", "k")], &["ctor"]),
        Row { failed: vec![failed("c", "typescript")], ..row("named by a failed reference outside the set", &["b"], vec![call("a", "b")], &[]) },
        Row { failed: vec![failed("a", "typescript")], ..row("named by a failed reference inside the set", &["b"], vec![call("a", "b")], &["b"]) },
        Row { failed: vec![failed("c", "python")], ..row("named by a failed reference of another language", &["b"], vec![call("a", "b")], &["b"]) },
        Row { search: mentions(&[("n.ts", 1)]), ..row("mentioned outside the set", &["b"], vec![call("a", "b")], &[]) },
        Row { search: mentions(&[("m.ts", 3), ("m.ts", 8)]), ..row("mentioned only in the set and its own lines", &["b"], vec![call("a", "b")], &["b"]) },
        Row { search: Err("boom".into()), not_run: Some("search cannot run: boom"), ..row("search cannot run", &["b"], vec![call("a", "b")], &[]) },
    ];
    for r in rows {
        let mut store = FakeStore { nodes: nodes(), uses: r.uses, failed: r.failed, ..Default::default() };
        store.parents = HashMap::from([("i".into(), vec!["a".into()]), ("ctor".into(), vec!["k".into()])]);
        let io = FakeIo::default();
        io.answers.borrow_mut().push_back(r.search);
        let candidates: Vec<String> = r.candidates.iter().map(|id| id.to_string()).collect();
        let step = find_orphaned_by(&store, &io, &["a".into()], &candidates).unwrap();
        let ids: Vec<&str> = step.orphaned.iter().map(|n| n.id.as_str()).collect();
        assert_eq!(ids, r.orphaned, "{}", r.name);
        assert_eq!(step.not_run.as_deref(), r.not_run, "{}", r.name);
    }
}
