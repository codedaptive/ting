// codechi:test zit
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::support::cold_index::{cold_index, Snapshot};
use ::resolve_base::context::ColdContext;
use ::shared::{Edge, FileRecord, Language, Node, UnresolvedReference};

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Tree {
    root: TempDir,
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    refs: Vec<UnresolvedReference>,
    records: Vec<FileRecord>,
}

fn extract_tree(files: &[(&str, &str)]) -> Tree {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let root = TempDir(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../ambient-reach-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )));
    std::fs::create_dir_all(&root.0).unwrap();
    let mut tree = Tree { root, nodes: Vec::new(), edges: Vec::new(), refs: Vec::new(), records: Vec::new() };
    for &(path, text) in files {
        let full = tree.root.0.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
        let language = ::source_files::detect_language(path, Some(text), None, None);
        if matches!(language, Language::Unknown | Language::Yaml) || path.ends_with(".csproj") {
            continue;
        }
        let mut found = match ::extract::extract_file(path, text, language) {
            Err(::extract_base::KernelError::Unsupported(_)) => ::extract::extract_language_source(path, text, language),
            result => result,
        }.unwrap_or_else(|error| panic!("extract {path}: {error:?}"));
        for reference in &mut found.unresolved_references {
            reference.file_path.get_or_insert_with(|| path.to_string());
            reference.language.get_or_insert(language);
            reference.row_id = Some(i64::try_from(tree.refs.len() + 1).unwrap());
            tree.refs.push(reference.clone());
        }
        tree.records.push(FileRecord {
            path: path.to_string(), content_hash: format!("{:x}", text.len()), language,
            size: text.len() as u64, modified_at: 0, indexed_at: 0,
            node_count: found.nodes.len() as u32, errors: None, test_level: None, generated: None, reads_env: None,
        });
        tree.nodes.extend(found.nodes);
        tree.edges.extend(found.edges);
    }
    tree
}

type EdgeKey = (String, String, String, String, String);

fn edge_keys(snapshot: &Snapshot, nodes: &[Node], changed: &str) -> BTreeSet<EdgeKey> {
    let by_id: HashMap<_, _> = nodes.iter().map(|node| (node.id.as_str(), node)).collect();
    snapshot.edges.iter().filter_map(|edge| {
        let (head, tail) = edge.split_once(" -> ").unwrap();
        let (kind, source) = head.split_once(' ').unwrap();
        let (target, _) = tail.split_once(" @").unwrap();
        let source_node = by_id.get(source).unwrap();
        let target_node = by_id.get(target).unwrap();
        (source_node.file_path != changed).then(|| (
            source.to_string(), kind.to_string(), target_node.name.clone(), target_node.file_path.clone(), target.to_string()
        ))
    }).collect()
}

fn ref_keys(snapshot: &Snapshot, changed: &str) -> BTreeSet<(String, String)> {
    snapshot.references.iter().filter_map(|row| {
        let fields: Vec<_> = row.trim_start_matches('[').trim_end_matches(']').split(", ").collect();
        let text = |field: &str| -> String {
            serde_json::from_str(field.strip_prefix("Text(").unwrap().strip_suffix(')').unwrap()).unwrap()
        };
        (text(fields[5]) != changed).then(|| (row.clone(), text(fields[1])))
    }).collect()
}

#[derive(Clone, Copy)]
enum Expectation { Covered, Unknown(Language), NoOtherFileMoves, NoOtherFileMovesUnknown(Language), NoOtherFileMovesReachUnchecked }

fn check_reach<'a>(common: &[(&'a str, &'a str)], changed: &'a str, old: &'a str, new: &'a str, expected: Expectation) {
    let mut before_files = common.to_vec();
    before_files.push((changed, old));
    let mut after_files = common.to_vec();
    after_files.push((changed, new));
    let before = extract_tree(&before_files);
    let after = extract_tree(&after_files);
    let (_, before_snapshot, _) = cold_index(&before_files, &[], 1, 1000);
    let (_, after_snapshot, _) = cold_index(&after_files, &[], 1, 1000);
    let old_edges = edge_keys(&before_snapshot, &before.nodes, changed);
    let new_edges = edge_keys(&after_snapshot, &after.nodes, changed);
    let edge_diff: Vec<_> = old_edges.symmetric_difference(&new_edges).collect();
    let old_refs = ref_keys(&before_snapshot, changed);
    let new_refs = ref_keys(&after_snapshot, changed);
    let ref_diff: Vec<_> = old_refs.symmetric_difference(&new_refs).collect();
    if matches!(expected, Expectation::NoOtherFileMoves | Expectation::NoOtherFileMovesUnknown(_) | Expectation::NoOtherFileMovesReachUnchecked) {
        assert!(edge_diff.is_empty() && ref_diff.is_empty(), "unexpected cold difference: {changed}; edges {edge_diff:?}; refs {ref_diff:?}");
        if matches!(expected, Expectation::NoOtherFileMovesReachUnchecked) {
            return;
        }
    } else {
        assert!(!edge_diff.is_empty() || !ref_diff.is_empty(), "fixture has no cold difference: {changed}; edges {old_edges:?} -> {new_edges:?}; refs {old_refs:?} -> {new_refs:?}");
    }
    let old_nodes: Vec<_> = before.nodes.iter().filter(|n| n.file_path == changed).cloned().collect();
    let new_nodes: Vec<_> = after.nodes.iter().filter(|n| n.file_path == changed).cloned().collect();
    let ctx = ColdContext::new(&after.root.0, &after.nodes, &after.records, &after.edges, &after.refs);
    let reach = ::resolve::ambient_reach(&ctx, changed, &old_nodes, &new_nodes, Some(old));
    match expected {
        Expectation::Unknown(language) | Expectation::NoOtherFileMovesUnknown(language) => {
            assert!(reach.unknown.contains(&language), "missing unknown {language:?}");
        }
        Expectation::NoOtherFileMovesReachUnchecked => unreachable!(),
        Expectation::Covered | Expectation::NoOtherFileMoves => {
            if matches!(expected, Expectation::NoOtherFileMoves) {
                assert!(reach.target_names.is_empty(), "unexpected targets: {:?}", reach.target_names);
                assert!(reach.parked_keys.is_empty(), "unexpected parked keys: {:?}", reach.parked_keys);
            }
            for edge in edge_diff {
                assert!(reach.target_names.contains(&edge.2), "missing edge {edge:?}");
            }
            for (_, name) in ref_diff {
                let tail = name.rsplit('.').next().unwrap().rsplit("::").next().unwrap();
                assert!(reach.parked_keys.contains(name) || reach.parked_keys.contains(tail), "missing reference {name}");
            }
        }
    }
}

macro_rules! row {
    ($name:ident, $common:expr, $path:expr, $old:expr, $new:expr, $expected:expr) => {
        #[test]
        fn $name() { check_reach($common, $path, $old, $new, $expected); }
    };
}

const HANDLERS: &str = "class HandlerA:\n    def run(self):\n        pass\n\nclass HandlerB:\n    def run(self):\n        pass\n";
const WORKER: &str = "from mod import host\n\ndef invoke():\n    host.run()\n";

row!(python_external_write, &[("classes.py", HANDLERS), ("mod.py", "host = None\n\ndef invoke():\n    host.run()\n")], "loader.py", "from classes import HandlerA, HandlerB\nimport mod\nmod.host = HandlerA()\n", "from classes import HandlerA, HandlerB\nimport mod\nmod.host = HandlerB()\n", Expectation::Covered);
row!(python_own_module_write, &[("classes.py", HANDLERS), ("worker.py", WORKER)], "mod.py", "from classes import HandlerA, HandlerB\nhost = HandlerA()\n", "from classes import HandlerA, HandlerB\nhost = HandlerB()\n", Expectation::NoOtherFileMovesReachUnchecked);
row!(python_conftest_fixture, &[("classes.py", HANDLERS), ("test_app.py", "def test_app(host):\n    host.run()\n")], "conftest.py", "import pytest\nfrom classes import HandlerA, HandlerB\n@pytest.fixture\ndef host():\n    return HandlerA()\n", "import pytest\nfrom classes import HandlerA, HandlerB\n@pytest.fixture\ndef host():\n    return HandlerB()\n", Expectation::Covered);
row!(c_header_define_rename, &[("main.c", "#include \"defs.h\"\nstruct legacy_value { int a; };\nstruct current_value { int b; };\nstruct Holder { value *item; };\n")], "defs.h", "#define value legacy_value\n", "#define value current_value\n", Expectation::Covered);
row!(cpp_namespace_alias, &[("types.hpp", "namespace lib { namespace files { class Reader {}; } }\nnamespace alt { namespace files { class Reader {}; } }\n"), ("main.cpp", "#include \"aliases.hpp\"\nstruct Holder { fs::Reader *item; };\n")], "aliases.hpp", "#include \"types.hpp\"\nnamespace fs = lib::files;\n", "#include \"types.hpp\"\nnamespace fs = alt::files;\n", Expectation::Unknown(Language::Cpp));
row!(csharp_global_using, &[("App.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\" />\n"), ("Models.cs", "namespace App.Models { public class User {} }\n"), ("Other.cs", "namespace App.Other { public class User {} }\n"), ("Program.cs", "namespace App { public class Program { public void Run() { var user = new User(); } } }\n")], "Globals.cs", "global using App.Models;\n", "global using App.Other;\n", Expectation::Covered);
row!(dart_export, &[("pubspec.yaml", "name: example\n"), ("lib/a.dart", "void alpha() {}\n"), ("lib/b.dart", "void alpha() {}\n"), ("lib/consumer.dart", "import 'barrel.dart';\nvoid run() { alpha(); }\n")], "lib/barrel.dart", "export 'a.dart';\n", "export 'b.dart';\n", Expectation::Covered);
row!(dart_part_of, &[("pubspec.yaml", "name: example\n"), ("lib/main.dart", "part 'part.dart';\nvoid beta() {}\n"), ("lib/other.dart", "part 'part.dart';\nvoid beta() {}\n"), ("lib/leaf.dart", "part of 'part.dart';\nvoid run() { beta(); }\n")], "lib/part.dart", "part of 'main.dart';\n", "part of 'other.dart';\n", Expectation::Unknown(Language::Dart));
row!(dart_part_of_plain, &[("pubspec.yaml", "name: example\n"), ("lib/main.dart", "part 'part.dart';\nvoid run() { beta(); }\n"), ("lib/other.dart", "part 'part.dart';\n")], "lib/part.dart", "part of 'main.dart';\nvoid beta() {}\n", "part of 'other.dart';\nvoid beta() {}\n", Expectation::NoOtherFileMovesUnknown(Language::Dart));
row!(dart_parts_change_fallback, &[("pubspec.yaml", "name: example\n"), ("lib/a.dart", "part of 'main.dart';\nvoid beta() {}\n"), ("lib/b.dart", "part of 'main.dart';\nvoid beta() {}\n"), ("lib/consumer.dart", "import 'main.dart';\nvoid run() { beta(); }\n")], "lib/main.dart", "part 'a.dart';\n", "part 'b.dart';\n", Expectation::Unknown(Language::Dart));
row!(go_dot_import_does_not_move_other_files, &[("go.mod", "module example.com/m\n"), ("store/store.go", "package store\nfunc Open() {}\ntype Reader struct{}\n"), ("app/b.go", "package app\nfunc run() { Open() }\n")], "app/a.go", "package app\n", "package app\nimport . \"example.com/m/store\"\nvar _ = Open\n", Expectation::NoOtherFileMoves);
row!(cpp_header_using_namespace_does_not_move_other_files, &[("lib.h", "namespace lib { class Reader {}; }\n"), ("main.cpp", "#include \"use.h\"\nReader make();\n")], "use.h", "#include \"lib.h\"\n", "#include \"lib.h\"\nusing namespace lib;\n", Expectation::NoOtherFileMoves);
row!(cpp_header_using_declaration_does_not_move_other_files, &[("lib.hpp", "namespace lib { class Reader {}; }\n"), ("main.cpp", "#include \"use.hpp\"\nReader make();\n")], "use.hpp", "#include \"lib.hpp\"\n", "#include \"lib.hpp\"\nusing lib::Reader;\n", Expectation::NoOtherFileMoves);
