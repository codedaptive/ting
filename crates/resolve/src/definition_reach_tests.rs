// codechi:test zut
use crate::{definition_reach, DefinitionChange, DefinitionReach};
use ::resolve_base::context::MemoryContext;
use ::shared::{Language, Node, NodeKind};
use std::collections::BTreeSet;

pub(super) fn node(path: &str, name: &str, kind: NodeKind, language: Language) -> Node {
    Node {
        id: format!("{path}::{name}"),
        kind,
        name: name.into(),
        qualified_name: format!("{path}::{name}"),
        file_path: path.into(),
        language,
        start_line: 1,
        end_line: 1,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: Some(true),
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

struct Row {
    name: &'static str,
    path: &'static str,
    language: Language,
    before: bool,
    after: bool,
    definition: bool,
    files: &'static [(&'static str, &'static str)],
    edges: &'static [(&'static str, &'static str)],
    parked: &'static [&'static str],
}

#[test]
fn zut_definition_reach() {
    let rows = [
        Row { name: "added index.ts", path: "src/foo/index.ts", language: Language::Typescript, before: false, after: true, definition: false, files: &[], edges: &[], parked: &["foo", "index.ts", "index", "module:foo", "module:index.ts", "module:index"] },
        Row { name: "removed __init__.py", path: "pkg/sub/__init__.py", language: Language::Python, before: true, after: false, definition: false, files: &[], edges: &[], parked: &["sub", "__init__.py", "__init__", "module:sub", "module:__init__.py", "module:__init__", "module:pkg"] },
        Row { name: "added mod.rs", path: "src/foo/mod.rs", language: Language::Rust, before: false, after: true, definition: false, files: &[], edges: &[], parked: &["foo", "mod.rs", "mod", "module:foo", "module:mod.rs", "module:mod"] },
        Row { name: "added plain file", path: "src/bar.ts", language: Language::Typescript, before: false, after: true, definition: false, files: &[], edges: &[], parked: &["src", "bar.ts", "bar", "module:src", "module:bar.ts", "module:bar"] },
        Row { name: "modified file", path: "src/bar.ts", language: Language::Typescript, before: true, after: true, definition: false, files: &[], edges: &[], parked: &[] },
        Row { name: "JS alias wildcard barrel", path: "src/a.ts", language: Language::Typescript, before: true, after: true, definition: true, files: &[("src/barrel.ts", "export * from './a';\n"), ("src/use.ts", "import { N as A } from './barrel';\nA();\n")], edges: &[("src/use.ts", "src/barrel.ts"), ("src/barrel.ts", "src/a.ts")], parked: &["A"] },
        Row { name: "JS alias without edge", path: "src/a.ts", language: Language::Typescript, before: true, after: true, definition: true, files: &[("src/use.ts", "import { N as A } from './a';\nA();\n")], edges: &[], parked: &[] },
        Row { name: "JS alias direct", path: "src/a.ts", language: Language::Typescript, before: true, after: true, definition: true, files: &[("src/use.ts", "import { N as A } from './a';\nA();\n")], edges: &[("src/use.ts", "src/a.ts")], parked: &["A"] },
        Row { name: "JS no alias", path: "src/a.ts", language: Language::Typescript, before: true, after: true, definition: true, files: &[("src/use.ts", "import { N } from './a';\nN();\n")], edges: &[("src/use.ts", "src/a.ts")], parked: &[] },
        Row { name: "JS unrelated barrel", path: "src/a.ts", language: Language::Typescript, before: true, after: true, definition: true, files: &[("src/other.ts", "export function N() {}\n"), ("src/barrel.ts", "export * from './other';\n"), ("src/use.ts", "import { N as A } from './barrel';\nA();\n")], edges: &[("src/use.ts", "src/barrel.ts"), ("src/barrel.ts", "src/other.ts")], parked: &[] },
        Row { name: "Python alias star barrel", path: "pkg/a.py", language: Language::Python, before: true, after: true, definition: true, files: &[("pkg/__init__.py", "from .a import *\n"), ("use.py", "from pkg import N as A\nA()\n")], edges: &[("use.py", "pkg/__init__.py"), ("pkg/__init__.py", "pkg/a.py")], parked: &["A"] },
    ];
    let mut failures = Vec::new();
    for row in rows {
        let result = std::panic::catch_unwind(|| {
            let mut ctx = MemoryContext::default();
            for &(from, to) in row.edges {
                ctx.add_import(from, to);
            }
            for &(path, text) in row.files {
                ctx.add_file(path, text);
                ctx.add_node(node(path, path.rsplit('/').next().unwrap(), NodeKind::File, row.language));
                if path == "src/other.ts" {
                    ctx.add_node(node(path, "N", NodeKind::Function, row.language));
                }
            }
            let file = node(row.path, row.path.rsplit('/').next().unwrap(), NodeKind::File, row.language);
            let before = if row.before { vec![file.clone()] } else { vec![] };
            let mut after = if row.after { vec![file] } else { vec![] };
            if row.definition {
                after.push(node(row.path, "N", NodeKind::Function, row.language));
            }
            if row.after {
                let text = match (row.definition, row.language) {
                    (true, Language::Python) => "def N():\n    pass\n",
                    (true, _) => "export function N() {}\n",
                    _ => "",
                };
                ctx.add_file(row.path, text);
                for n in &after { ctx.add_node(n.clone()); }
            }
            let got = definition_reach(&ctx, &[DefinitionChange { path: row.path.into(), before, after, before_text: Some(String::new()) }]);
            let expected = DefinitionReach {
                target_names: BTreeSet::new(),
                parked_keys: row.parked.iter().map(|s| (*s).to_string()).collect(),
                unknown: if row.language == Language::Rust { BTreeSet::from([Language::Rust]) } else { BTreeSet::new() },
            };
            assert_eq!(got, expected, "{}", row.name);
        });
        if result.is_err() { failures.push(row.name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn zut_wildcard_reach_names() {
    use Language::{Python, Typescript};
    let js = "export * from './a';";
    for (case, language, before, after, names, unknown) in [
        ("gain", Typescript, Some(""), js, vec!["x", "y"], vec![]),
        ("loss", Typescript, Some(js), "", vec!["x", "y"], vec![]),
        ("public", Python, Some(""), "from .a import *", vec!["x"], vec![]),
        ("filtered chain", Python, Some(""), "from .mid import *", vec!["other"], vec![]),
        ("only exported", Typescript, Some(""), "export * from './mid';", vec!["visible"], vec![]),
        ("missing", Typescript, None, js, vec![], vec![Typescript]),
        ("unchanged", Typescript, Some(js), "export * from './a';\nconst n = 1;", vec![], vec![]),
    ] {
        let mut ctx = MemoryContext::default();
        let path = if language == Python { "pkg/__init__.py" } else { "src/index.ts" };
        ctx.add_file(path, after);
        let mut add = |source, name: &str, kind, exported| {
            let mut item = node(source, name, kind, language);
            item.qualified_name = name.into();
            item.is_exported = Some(exported);
            ctx.add_node(item);
        };
        match case {
            "filtered chain" => {
                add("pkg/mid.py", "other", NodeKind::Function, false);
                add("pkg/deep.py", "x", NodeKind::Function, false);
                ctx.add_file("pkg/mid.py", "__all__ = [\"other\"]\ndef other(): pass\nfrom .deep import *\n");
                ctx.add_file("pkg/deep.py", "def x(): pass\n");
            }
            "only exported" => {
                add("src/mid.ts", "visible", NodeKind::Function, true);
                add("src/mid.ts", "local", NodeKind::Function, false);
                add("src/mid.ts", "dep", NodeKind::Import, true);
                ctx.add_file("src/mid.ts", "import { dep } from './dep';\nfunction local() {}\nexport function visible() {}");
            }
            "public" => {
                add("pkg/a.py", "x", NodeKind::Variable, false);
                add("pkg/a.py", "_hidden", NodeKind::Variable, false);
                ctx.add_file("pkg/a.py", "x = 1\n_hidden = 2\n");
            }
            _ => {
                add("src/a.ts", "x", NodeKind::Variable, true);
                add("src/a.ts", "y", NodeKind::Variable, true);
                ctx.add_file("src/a.ts", "export const x = 1, y = 2;");
            }
        }
        let file = node(path, path, NodeKind::File, language);
        let change = DefinitionChange {
            path: path.into(),
            before: vec![file.clone()],
            after: vec![file],
            before_text: before.map(str::to_owned),
        };
        let expected: BTreeSet<_> = names.into_iter().map(str::to_owned).collect();
        assert_eq!(definition_reach(&ctx, &[change]), DefinitionReach {
            target_names: expected.clone(),
            parked_keys: expected,
            unknown: unknown.into_iter().collect(),
        }, "{case}");
    }
}

#[test]
fn zut_changed_barrels_and_aliases() {
    use Language::{Rust, Typescript};
    let js = "export * from './a';";
    let keys = vec!["src", "index.ts", "index", "module:src", "module:index.ts", "module:index", "x"];
    for (case, language, barrel, added, before, after, targets, parked, unknown) in [
        ("missing alias", Typescript, false, false, None, Some("export function x() {}"), vec![], vec!["y"], vec![Typescript]),
        ("added", Typescript, true, true, None, Some(js), vec!["x"], keys.clone(), vec![]),
        ("removed", Typescript, true, false, Some(js), None, vec!["x"], keys, vec![]),
        ("barrel alias", Typescript, true, false, Some(""), Some(js), vec!["x"], vec!["x", "y"], vec![]),
        ("rust glob", Rust, true, false, Some("mod a;"), Some("mod a;\npub use crate::a::*;"), vec![], vec![], vec![Rust]),
        ("rust alias", Rust, false, false, Some(""), Some("pub fn x() {}"), vec![], vec![], vec![Rust]),
    ] {
        let mut ctx = MemoryContext::default();
        let (index, source, text, importer, binding) = match (language, barrel) {
            (Rust, _) => ("src/lib.rs", "src/a.rs", "pub fn x() {}", "src/lib.rs", "mod a;\nuse crate::a::x as y;"),
            (_, true) => ("src/index.ts", "src/a.ts", "export function x() {}", "src/use.ts", "import { x as y } from './index';"),
            _ => ("src/index.ts", "src/a.ts", "export function x() {}", "src/use.ts", "import { x as y } from './a';"),
        };
        let path = if barrel { index } else { source };
        let mut item = node(source, "x", NodeKind::Function, language);
        item.qualified_name = "x".into();
        ctx.add_file(source, text);
        ctx.add_node(item.clone());
        if let Some(content) = after {
            ctx.add_file(path, content);
        }
        if !barrel || (language == Typescript && !added && after.is_some()) {
            ctx.add_file(importer, binding);
            ctx.add_import(importer, path);
        }
        let file = node(path, path, NodeKind::File, language);
        let mut change = DefinitionChange {
            path: path.into(),
            before: if added { vec![] } else { vec![file.clone()] },
            after: if after.is_some() { vec![file] } else { vec![] },
            before_text: before.map(str::to_owned),
        };
        if !barrel {
            change.after.push(item);
        }
        assert_eq!(definition_reach(&ctx, &[change]), DefinitionReach {
            target_names: targets.into_iter().map(str::to_owned).collect(),
            parked_keys: parked.into_iter().map(str::to_owned).collect(),
            unknown: unknown.into_iter().collect(),
        }, "{case}");
    }
}

#[test]
fn zut_rust_alias_without_import_ref() {
    use ::shared::Visibility::{Private, Public};
    for (visibility, text) in [
        (Public, "mod c;\npub fn x() {}"),
        (Private, "mod c;\nfn x() {}"),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("Cargo.toml", "[package]\nname = \"sample\"\nedition = \"2021\"\n");
        ctx.add_file("src/lib.rs", "mod a;\nuse crate::a::x as parent_alias;\n");
        ctx.add_file("src/a/c.rs", "use super::x as y;\npub fn run() { y(); }\n");
        let path = "src/a.rs";
        ctx.add_file(path, text);
        let file = node(path, "a.rs", NodeKind::File, Language::Rust);
        let mut item = node(path, "x", NodeKind::Function, Language::Rust);
        item.qualified_name = "x".into();
        item.visibility = Some(visibility);
        item.is_exported = None;
        item.start_line = 2;
        item.end_line = 2;
        ctx.add_node(item.clone());
        let change = DefinitionChange {
            path: path.into(),
            before: vec![file.clone()],
            after: vec![file, item],
            before_text: Some("mod c;\n".into()),
        };
        let reach = definition_reach(&ctx, &[change]);
        assert_eq!(reach.unknown, BTreeSet::from([Language::Rust]), "{visibility:?}");
        assert!(reach.parked_keys.is_empty(), "{visibility:?}");
    }
}

#[test]
fn zut_wildcard_chain_and_member_names() {
    use Language::Typescript;
    for (case, barrel, source, text, name, qualified) in [
        ("nested wildcard", "export * from './mid';", "src/b.ts", "export const x = 1;", "x", "x"),
        ("destructured member", "export * from './a';", "src/a.ts", "export const { f } = d;", "f", "d::f"),
    ] {
        let mut ctx = MemoryContext::default();
        let path = "src/index.ts";
        ctx.add_file(path, barrel);
        ctx.add_file("src/mid.ts", "export * from './b';");
        ctx.add_file(source, text);
        let mut item = node(source, name, NodeKind::Constant, Typescript);
        item.qualified_name = qualified.into();
        ctx.add_node(item);
        let file = node(path, path, NodeKind::File, Typescript);
        let change = DefinitionChange {
            path: path.into(),
            before: vec![file.clone()],
            after: vec![file],
            before_text: Some(String::new()),
        };
        let reach = definition_reach(&ctx, &[change]);
        assert_eq!(reach.target_names, BTreeSet::from([name.to_owned()]), "{case}");
        assert_eq!(reach.parked_keys, BTreeSet::from([name.to_owned()]), "{case}");
    }
}
