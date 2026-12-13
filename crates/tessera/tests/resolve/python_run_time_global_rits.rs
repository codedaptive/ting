//! Python calls through run-time module globals.

use ::shared::EdgeKind;

use crate::support::e2e::Graph;

#[test]
fn python_run_time_global_calls_file_named_functions() {
    let graph = Graph::index_with_imports(&[
        ("ccting.json", r#"{"resolve": [{"language": "python", "call": "host.<name>", "to": ["land/**/<name>.py"]}, {"language": "python", "call": "core.<name>", "to": ["land/core/**/<name>.py"]}]}"#),
        ("land/add_evidence.py", "from __future__ import annotations\n\nhost: object\ncore: object\n\n\ndef add_evidence(x):\n    host.die(\"no\")\n    host.batch_queue(x)\n    host.json.loads(x)\n    host.stray()\n    tools.die(\"x\")\n    core.die(\"c\")\n\n\ndef with_param(host):\n    host.die(\"p\")\n"),
        ("land/core/shared/die.py", "def die(msg):\n    raise SystemExit(msg)\n"),
        ("land/session/question/die.py", "def die(msg):\n    return msg\n"),
        ("land/batch_queue.py", "def batch_queue(x):\n    return x\n"),
        ("land/misc.py", "def stray():\n    return 1\n"),
    ]);

    for (caller, line, target, expected) in [
        ("add_evidence", 9, "batch_queue", vec!["land/batch_queue.py"]),
        ("add_evidence", 13, "die", vec!["land/core/shared/die.py"]),
        ("add_evidence", 8, "die", vec![]),
        ("add_evidence", 10, "loads", vec![]),
        ("add_evidence", 11, "stray", vec![]),
        ("add_evidence", 12, "die", vec![]),
        ("with_param", 17, "die", vec![]),
    ] {
        let source = graph.nodes().iter().find(|node| node.file_path == "land/add_evidence.py" && node.name == caller).expect("caller");
        let mut actual: Vec<_> = graph.all_edges().iter()
            .filter(|edge| edge.kind == EdgeKind::Calls && edge.source == source.id && edge.line == Some(line))
            .filter_map(|edge| {
                let node = graph.nodes().iter().find(|node| node.id == edge.target)?;
                if node.name != target { return None; }
                let meta = edge.metadata.as_ref();
                Some((node.file_path.as_str(), meta.and_then(|m| m.get("confidence")?.as_f64()), meta.and_then(|m| m.get("resolvedBy")?.as_str())))
            })
            .collect();
        actual.sort_by_key(|row| row.0);
        let expected: Vec<_> = expected.into_iter().map(|path| (path, Some(0.9), Some("declared"))).collect();
        assert_eq!(actual, expected, "{caller} line {line} -> {target}");
    }
}
