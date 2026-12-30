// codechi:test zit
use std::collections::{BTreeMap, BTreeSet};

use crate::support::cold_index::{cold_index, Snapshot};
use ::resolve_base::context::MemoryContext;
use ::shared::{Language, Node};

struct Case {
    path: &'static str,
    before: &'static str,
    after: &'static str,
    files: &'static [(&'static str, &'static str)],
}

const RUST: Case = Case {
    path: "src/factory.rs",
    before: "use crate::types::{Alpha, Beta};\npub struct Factory;\nimpl Factory { pub fn make() -> Alpha { Alpha } }\n",
    after: "use crate::types::{Alpha, Beta};\npub struct Factory;\nimpl Factory { pub fn make() -> Beta { Beta } }\n",
    files: &[
        ("Cargo.toml", "[package]\nname = \"reach\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("src/types.rs", "pub struct Alpha;\npub struct Beta;\nimpl Alpha { pub fn run(&self) {} }\nimpl Beta { pub fn run(&self) {} pub fn go(&self) {} }\n"),
        ("src/main.rs", "mod factory;\nmod types;\nuse factory::Factory;\nfn main() { Factory::make().run(); Factory::make().go(); }\n"),
    ],
};

const JAVA: Case = Case {
    path: "src/Factory.java",
    before: "package sample;\nclass Factory { static Alpha make() { return null; } }\n",
    after: "package sample;\nclass Factory { static Beta make() { return null; } }\n",
    files: &[
        ("src/Alpha.java", "package sample;\nclass Alpha { void run() {} }\n"),
        ("src/Beta.java", "package sample;\nclass Beta { void run() {} }\n"),
        ("src/Use.java", "package sample;\nclass Use { void invoke() { Factory.make().run(); } }\n"),
    ],
};

const GO: Case = Case {
    path: "factory.go",
    before: "package pkg\nfunc (f Factory) Make() Alpha { return Alpha{} }\n",
    after: "package pkg\nfunc (f Factory) Make() Beta { return Beta{} }\n",
    files: &[
        ("go.mod", "module example.com/pkg\n"),
        ("types.go", "package pkg\ntype Factory struct{}\ntype Alpha struct{}\ntype Beta struct{}\nfunc (a Alpha) Run() {}\nfunc (b Beta) Run() {}\n"),
        ("use.go", "package pkg\nfunc Use(factory Factory) { factory.Make().Run() }\n"),
    ],
};

const PYTHON: Case = Case {
    path: "factory.py",
    before: "from types_local import Alpha, Beta\ndef make():\n    return Alpha()\n",
    after: "from types_local import Alpha, Beta\ndef make():\n    return Beta()\n",
    files: &[
        ("types_local.py", "class Alpha:\n    def run(self):\n        pass\n\nclass Beta:\n    def run(self):\n        pass\n"),
        ("use.py", "from factory import make\ndef invoke():\n    make().run()\n"),
    ],
};

const PYTHON_ANNOTATED: Case = Case {
    path: "factory.py",
    before: "from types_local import Alpha, Beta\ndef make() -> Alpha:\n    return Alpha()\n",
    after: "from types_local import Alpha, Beta\ndef make() -> Beta:\n    return Beta()\n",
    files: &[
        ("types_local.py", "class Alpha:\n    def run(self):\n        pass\n    def stop(self):\n        pass\n\nclass Beta:\n    def run(self):\n        pass\n    def go(self):\n        pass\n"),
        ("use.py", "from factory import make\ndef invoke():\n    make().run()\n    make().go()\n    make().stop()\n"),
    ],
};

fn files(case: &Case, text: &'static str) -> Vec<(&'static str, &'static str)> {
    let mut files = case.files.to_vec();
    files.push((case.path, text));
    files
}

fn indexed(files: &[(&str, &str)]) -> (MemoryContext, Vec<Node>) {
    let mut ctx = MemoryContext::default();
    let mut nodes = Vec::new();
    for &(path, text) in files {
        let language = ::source_files::detect_language(path, Some(text), None, None);
        if matches!(language, Language::Unknown | Language::Yaml) {
            ctx.add_disk_file(path, text);
            continue;
        }
        ctx.add_file(path, text);
        for node in ::extract::extract_file(path, text, language).unwrap().nodes {
            ctx.add_node(node.clone());
            nodes.push(node);
        }
    }
    (ctx, nodes)
}

fn edges(snapshot: &Snapshot, nodes: &[Node], path: &str) -> BTreeSet<(String, String, String)> {
    snapshot.edges.iter().filter_map(|edge| {
        let (source, rest) = edge.split_once(" -> ").unwrap();
        let (target, rest) = rest.split_once(" @").unwrap();
        let location = rest.split_once(' ').unwrap().0;
        let source_id = source.split_once(' ').map_or(source, |(_, id)| id);
        if nodes.iter().any(|node| node.id == source_id && node.file_path == path) {
            return None;
        }
        let target = nodes.iter().find(|node| node.id == target)
            .unwrap_or_else(|| panic!("missing target node {target}"));
        Some((format!("{source} @{location}"), format!("{}::{}", target.file_path, target.qualified_name), target.name.clone()))
    }).collect()
}

fn parked(snapshot: &Snapshot, path: &str) -> BTreeMap<String, (String, String)> {
    let text = regex::Regex::new(r#"Text\(("(?:\\.|[^"\\])*")\)"#).unwrap();
    snapshot.references.iter().filter(|row| row.contains("Text(\"failed\")")).filter_map(|row| {
        let fields: Vec<String> = text.captures_iter(row)
            .map(|capture| serde_json::from_str(&capture[1]).unwrap())
            .collect();
        (fields[3] != path).then(|| (row.clone(), (fields[1].clone(), fields[2].clone())))
    }).collect()
}

fn changed(case: &Case) -> (BTreeSet<String>, BTreeSet<String>, bool, ::resolve::ReturnTypeReach) {
    let before_files = files(case, case.before);
    let after_files = files(case, case.after);
    let (_, old, _) = cold_index(&before_files, &[], 1, 100);
    let (_, new, _) = cold_index(&after_files, &[], 1, 100);
    let (_, before_nodes) = indexed(&before_files);
    let (ctx, after_nodes) = indexed(&after_files);
    let before: Vec<_> = before_nodes.iter().filter(|node| node.file_path == case.path).cloned().collect();
    let after: Vec<_> = after_nodes.iter().filter(|node| node.file_path == case.path).cloned().collect();
    let reach = ::resolve::return_type_reach(&ctx, case.path, &before, &after, Some(case.before));
    let old_edges = edges(&old, &before_nodes, case.path);
    let new_edges = edges(&new, &after_nodes, case.path);
    let changed_edges: Vec<_> = old_edges.symmetric_difference(&new_edges).collect();
    let caller_changed = changed_edges.iter().any(|(source, _, _)| {
        before_nodes.iter().chain(&after_nodes).any(|node| {
            node.file_path != case.path && matches!(node.name.as_str(), "invoke" | "Use" | "main")
                && source.split_once(' ').is_some_and(|(_, id)| id.starts_with(&node.id))
        })
    });
    let targets = changed_edges.iter().map(|(_, _, name)| name.clone()).collect();
    let old_refs = parked(&old, case.path);
    let new_refs = parked(&new, case.path);
    if case.path == RUST.path {
        let is_go = |(name, kind): &(String, String)| {
            ::store::reference_tail::reference_name_tail(name, Some(kind)) == "go"
        };
        assert!(old_refs.values().any(is_go) && !new_refs.values().any(is_go), "Rust go must leave the parked references");
        assert!(new_edges.iter().any(|(source, _, name)| {
            after_nodes.iter().any(|node| node.name == "main" && source.contains(&node.id)) && name == "go"
        }), "Rust go must bind from the unchanged caller");
    }
    let keys = old_refs.iter().filter(|(row, _)| !new_refs.contains_key(*row))
        .chain(new_refs.iter().filter(|(row, _)| !old_refs.contains_key(*row)))
        .map(|(_, (name, kind))| ::store::reference_tail::reference_name_tail(name, Some(kind)))
        .collect();
    (targets, keys, caller_changed, reach)
}

fn check_declared(case: &Case) {
    let (targets, parked, caller_changed, reach) = changed(case);
    assert!(caller_changed, "{}: unchanged caller must change binding", case.path);
    assert!(!targets.is_empty() || !parked.is_empty(), "{}: cold change must not be empty", case.path);
    assert!(targets.is_subset(&reach.target_names), "{}: changed targets {targets:?}, reach {:?}", case.path, reach.target_names);
    assert!(parked.is_subset(&reach.parked_keys), "{}: changed parked keys {parked:?}, reach {:?}", case.path, reach.parked_keys);
}

macro_rules! declared_cases {
    ($($name:ident: $case:expr),+ $(,)?) => {
        $(#[test] fn $name() { check_declared(&$case); })+
    };
}

declared_cases! {
    rust_declared_return_reach_covers_cold_changes: RUST,
    java_declared_return_reach_covers_cold_changes: JAVA,
    go_declared_return_reach_covers_cold_changes: GO,
    python_annotated_return_reach_covers_cold_changes: PYTHON_ANNOTATED,
}

#[test]
fn python_inferred_return_reach_is_knowingly_not_a_cold_build_answer() {
    let (targets, parked, caller_changed, reach) = changed(&PYTHON);
    assert!(caller_changed && (!targets.is_empty() || !parked.is_empty()), "Python inferred return must change the cold caller binding");
    assert!(reach.target_names.is_empty() && reach.parked_keys.is_empty() && reach.unknown.is_empty(),
        "Python inferred return reach is knowingly not a cold build's answer");
}
