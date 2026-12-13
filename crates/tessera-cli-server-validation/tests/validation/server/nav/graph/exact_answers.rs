use super::*;

/// The fork always prints provenance, including null when the edge has none.
fn fork_edges(edges: &[Edge]) -> Vec<Value> {
    edges.iter().map(|edge| {
        let mut value = serde_json::to_value(edge).unwrap();
        if edge.provenance.is_none() {
            value.as_object_mut().unwrap().insert("provenance".into(), Value::Null);
        }
        value
    }).collect()
}

pub(super) fn validation_callers_json_is_the_forks_object_key_for_key() {
    let p = &small();
    let (beta, alpha) = (def(p, "beta", "color.ts"), def(p, "alpha", "color.ts"));
    let (nodes, edges) = reached(p, "callers", &beta, 1);
    assert_eq!(nodes, vec![alpha.clone()]);
    let rel = relationships("callers", &edges, &alpha.id);
    let mut listed = with_id(&alpha);
    listed["relationships"] = rel.clone();
    listed["lines"] = json!([1]);
    listed["recursive"] = json!(false);
    let mut union = cli_node(&alpha);
    union["relationships"] = rel;
    union["lines"] = json!([1]);
    union["recursive"] = json!(false);
    let expected = json!({
        "symbol": "beta",
        "targets": [definition(&beta)],
        "ambiguous": false,
        "aggregation": "definition",
        "filteredOut": false,
        "definitions": [{
            "definition": definition(&beta),
            "roots": [beta.id],
            "callers": [listed],
            "edges": fork_edges(&edges),
            "total": 1,
            "limit": 20,
            "truncated": false,
        }],
        "callers": [union],
        "total": 1,
        "limit": 20,
        "truncated": false,
    });
    assert_eq!(json_text(p, "callers", "beta", &[]).1, pretty(&expected));
}

pub(super) fn validation_color_callers_flags_and_environment_follow_the_fork() {
    let p = &small();
    let plain = "\nCallers of \"beta\" (1):\n\nfunction beta (typescript) — color.ts:2\nfunction    alpha\n  color.ts:1\n\n";
    let got = run(p, "callers", "beta", &[]);
    assert_eq!(got, answered("callers", plain, &got));
    // The fork's lines are colored; the end block after them never is (`end_block` refuses an escape there).
    let colored = "\x1b[1m\nCallers of \"beta\" (1):\n\x1b[0m\n\x1b[2mfunction beta (typescript) — color.ts:2\x1b[0m\n\x1b[36mfunction    \x1b[0m\x1b[37malpha\x1b[0m\x1b[2m\x1b[0m\n\x1b[2m  color.ts:1\x1b[0m\n\n";
    let repo = p.repo_text();
    for args in [vec!["--color", "callers", "beta", "-p", repo.as_str()], vec!["callers", "--color", "beta", "-p", repo.as_str()]] {
        let got = p.run(&args);
        assert_eq!(got, answered("callers", colored, &got), "{args:?}");
    }
    let args = ["callers", "beta", "-p", repo.as_str()];
    let got = p.run_in(&p.repo(), &[("FORCE_COLOR", "1")], &args);
    assert_eq!(got, answered("callers", colored, &got));
    let got = p.run_in(&p.repo(), &[("NO_COLOR", "1")], &["--color", "callers", "beta", "-p", repo.as_str()]);
    assert_eq!(got, answered("callers", colored, &got));
    for argv in [vec!["--no-color", "callers", "beta", "-p", repo.as_str()], vec!["callers", "beta", "-p", repo.as_str(), "--no-color"], vec!["--color", "--no-color", "callers", "beta", "-p", repo.as_str()], vec!["--no-color", "--color", "callers", "beta", "-p", repo.as_str()]] {
        let got = p.run_in(&p.repo(), &[("FORCE_COLOR", "1")], &argv);
        assert_eq!(got, answered("callers", plain, &got), "{argv:?}");
    }
    let got = p.run_in(&p.repo(), &[("NO_COLOR", "1")], &args);
    assert_eq!(got, answered("callers", plain, &got));
    let json = p.run(&["callers", "beta", "-p", repo.as_str(), "-j"]);
    assert_eq!(p.run(&["--color", "callers", "beta", "-p", repo.as_str(), "-j"]), json);
    assert!(!json.out.contains('\x1b') && !json.err.contains('\x1b'));
}

pub(super) fn validation_impact_json_and_text_are_the_forks() {
    let p = &small();
    let f13 = def(p, "f13", "chain.ts");
    let (nodes, edges) = reached(p, "impact", &f13, 1);
    assert_eq!(nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), vec!["f13", "f14"]);
    let expected = json!({
        "symbol": "f13",
        "depth": 1,
        "targets": [definition(&f13)],
        "ambiguous": false,
        "aggregation": "definition",
        "filteredOut": false,
        "definitions": [{
            "definition": definition(&f13),
            "roots": [f13.id],
            "nodeCount": nodes.len(),
            "edgeCount": edges.len(),
            "affected": nodes.iter().map(with_id).collect::<Vec<_>>(),
            "edges": fork_edges(&edges),
        }],
        "nodeCount": nodes.len(),
        "edgeCount": edges.len(),
        "affected": nodes.iter().map(cli_node).collect::<Vec<_>>(),
    });
    assert_eq!(json_text(p, "impact", "f13", &["-d", "1"]).1, pretty(&expected));
    assert_text(
        p,
        "impact",
        "f13",
        &["-d", "1"],
        "\nImpact of changing \"f13\" — 2 affected symbols:\n\nfunction f13 (typescript) — chain.ts:14\nchain.ts\n  function    f13:14\n  function    f14:15\n\n",
    );
}
