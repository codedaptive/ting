//! Python imports loaded from file paths.

use ::shared::EdgeKind;

use crate::support::e2e::Graph;

#[test]
fn python_path_load_calls_imported_functions() {
    let graph = Graph::index_with_imports(&[
        ("bin/land_v55/zit_log_lines.py", "def zit_log_lines(text):\n    return text\n"),
        ("share/claude-hooks/segments.py", "def segments(x):\n    return x\n"),
        ("tests/unit/helper.py", "def helper():\n    return 1\n"),
        ("tests/unit/land-v55-zit_log_lines.py", "import importlib.util\nfrom pathlib import Path\n\nROOT = Path(__file__).resolve().parents[2]\n\n\ndef test_lines():\n    spec = importlib.util.spec_from_file_location('zit_log_lines', ROOT / 'bin/land_v55/zit_log_lines.py')\n    module = importlib.util.module_from_spec(spec)\n    spec.loader.exec_module(module)\n    assert module.zit_log_lines(\"a\") == \"a\"\n"),
        ("tests/unit/test_segments.py", "import importlib.util\nfrom pathlib import Path\n\nROOT = Path(__file__).resolve().parents[2]\nspec = importlib.util.spec_from_file_location(\"segments\", ROOT / \"share\" / \"claude-hooks\" / \"segments.py\")\nmodule = importlib.util.module_from_spec(spec)\nspec.loader.exec_module(module)\n\n\ndef test_segments():\n    assert module.segments(1) == 1\n"),
        ("tests/unit/test_sibling.py", "import importlib.util\nfrom pathlib import Path\n\n\ndef test_helper():\n    spec = importlib.util.spec_from_file_location(\"helper\", Path(__file__).with_name(\"helper.py\"))\n    loaded = importlib.util.module_from_spec(spec)\n    spec.loader.exec_module(loaded)\n    assert loaded.helper() == 1\n"),
        ("tests/unit/test_missing.py", "import importlib.util\nfrom pathlib import Path\n\nROOT = Path(__file__).resolve().parents[2]\n\n\ndef test_missing():\n    spec = importlib.util.spec_from_file_location('zit_log_lines', ROOT / 'bin/land_v55/missing.py')\n    module = importlib.util.module_from_spec(spec)\n    spec.loader.exec_module(module)\n    assert module.zit_log_lines(\"a\") == \"a\"\n"),
    ]);

    for (source_path, caller, target, expected) in [
        ("tests/unit/land-v55-zit_log_lines.py", "test_lines", "zit_log_lines", Some("bin/land_v55/zit_log_lines.py")),
        ("tests/unit/test_segments.py", "test_segments", "segments", Some("share/claude-hooks/segments.py")),
        ("tests/unit/test_sibling.py", "test_helper", "helper", Some("tests/unit/helper.py")),
        ("tests/unit/test_missing.py", "test_missing", "zit_log_lines", None),
    ] {
        let source = graph.nodes().iter().find(|node| node.file_path == source_path && node.name == caller).expect("caller");
        let actual: Vec<_> = graph.all_edges().iter()
            .filter(|edge| edge.kind == EdgeKind::Calls && edge.source == source.id)
            .filter_map(|edge| {
                let node = graph.nodes().iter().find(|node| node.id == edge.target)?;
                if node.name != target { return None; }
                let meta = edge.metadata.as_ref();
                Some((node.file_path.as_str(), meta.and_then(|m| m.get("confidence")?.as_f64()), meta.and_then(|m| m.get("resolvedBy")?.as_str())))
            })
            .collect();
        let expected: Vec<_> = expected.into_iter().map(|path| (path, Some(0.9), Some("import"))).collect();
        assert_eq!(actual, expected, "{source_path} {caller} -> {target}");
    }
}
