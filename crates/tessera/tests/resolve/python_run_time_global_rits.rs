//! Python calls through run-time module globals.

use ::shared::EdgeKind;

use crate::support::e2e::Graph;

#[test]
fn python_run_time_global_calls_file_named_functions() {
    let graph = Graph::index_with_imports(&[
        ("land/add_evidence.py", "from __future__ import annotations\n\nhost: object\n\n\ndef add_evidence(x):\n    host.die(\"no\")\n    host.batch_queue(x)\n    host.json.loads(x)\n    host.stray()\n    tools.die(\"x\")\n\n\ndef with_param(host):\n    host.die(\"p\")\n"),
        ("land/core/shared/die.py", "def die(msg):\n    raise SystemExit(msg)\n"),
        ("land/session/question/die.py", "def die(msg):\n    return msg\n"),
        ("land/batch_queue.py", "def batch_queue(x):\n    return x\n"),
        ("land/misc.py", "def stray():\n    return 1\n"),
    ]);

    for (caller, line, target, expected) in [
        ("add_evidence", 7, "die", vec!["land/core/shared/die.py", "land/session/question/die.py"]),
        ("add_evidence", 8, "batch_queue", vec!["land/batch_queue.py"]),
        ("add_evidence", 9, "loads", vec![]),
        ("add_evidence", 10, "stray", vec![]),
        ("add_evidence", 11, "die", vec!["land/core/shared/die.py", "land/session/question/die.py"]),
        ("with_param", 15, "die", vec![]),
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
        let expected: Vec<_> = expected.into_iter().map(|path| (path, Some(0.7), Some("instance-method"))).collect();
        assert_eq!(actual, expected, "{caller} line {line} -> {target}");
    }
}
