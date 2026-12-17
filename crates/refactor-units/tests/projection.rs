use index_data::units::{ImportSite, Units};
use shared_model::facts::FileFacts;
use refactor_units::{bind, folder, python_unit, visible};
use resolve_base_model::types::ImportMapping;
use std::collections::BTreeMap;

#[test]
fn folder_names() {
    let mut u = Units::default();
    assert_eq!(folder(""), ".");
    assert_eq!(folder("a/b"), "a/b");
    assert_eq!(python_unit("main.py", &mut u), ".");
    assert_eq!(python_unit("a/b/c.py", &mut u), "a/b");
    assert_eq!(u.names["a/b"], ["a.b".into(), "b".into()].into());
}

#[test]
fn public_names() {
    let exports = ["_Api".into(), "_f".into()].into();
    assert!(visible("f", "f", false, true, None));
    assert!(!visible("f", "f", false, false, None));
    assert!(!visible("_f", "_f", false, true, None));
    assert!(visible("_f", "_f", false, true, Some(&exports)));
    assert!(!visible("f", "f", false, true, Some(&exports)));
    assert!(!visible("run", "run", true, true, None));
    assert!(!visible("run", "_Api::run", true, false, None));
    assert!(visible("run", "_Api::run", true, false, Some(&exports)));
    assert!(!visible("_run", "Api::_run", true, true, None));
}

fn mapping(statement: &str) -> Vec<ImportMapping> {
    let mut words = statement.split_whitespace();
    let head = words.next().unwrap();
    let module = words.next().unwrap();
    let name = words.nth(1).unwrap_or(module);
    if name == "*" {
        return vec![];
    }
    vec![ImportMapping {
        source: module.into(),
        exported_name: name.into(),
        local_name: words.nth(1).unwrap_or(name).into(),
        is_default: false,
        is_namespace: head == "import",
        resolved_path: None,
    }]
}

#[test]
fn search_order_and_aliases() {
    let path = "pkg/__init__.py";
    let facts = FileFacts {
        roots: vec![(2, "old".into()), (5, "late".into())],
        symbolic: vec![(3, "ROOT".into(), "lib".into())],
        imports: vec![(1, "from cfg import ROOT".into(), false),
                      (4, "from api import play as run".into(), true)],
        ..Default::default()
    };
    let mut constants = FileFacts::default();
    constants.constants.insert("ROOT".into(), "src".into());
    let files = [("cfg.py".into(), constants)].into();
    let lookup = |line, module: &str, name: &str, roots: &[String]| {
        let target = match module {
            "cfg" if roots.is_empty() => "cfg.py".to_owned(),
            "api" if roots == ["src/lib", "old"] => format!("{}/api.py", roots[0]),
            _ => return None,
        };
        Some(ImportSite {file:path.into(), line, target, name:name.into()})
    };
    let mut u = Units::default();
    let mut missed = BTreeMap::new();
    bind(path, &facts, &files, &mut u, &mut missed, mapping, lookup, |_| false);
    assert!(missed.is_empty());
    assert_eq!(u.bindings[path]["run"], ["src/lib".into()].into());
    assert_eq!(u.reexports, [((path.into(), 4, "play".into()), "run".into())].into());
    assert_eq!(u.imports.len(), 2);
    u.tests.insert(path.into());
    u.reexports.clear();
    bind(path, &facts, &files, &mut u, &mut missed, mapping, lookup, |_| false);
    assert!(u.reexports.is_empty());
}

#[test]
fn unresolved_sites() {
    let facts = FileFacts {
        unknown: vec![1],
        symbolic: vec![(2, "UNKNOWN".into(), "sub".into())],
        imports: ["import signal", "from .lib import *", "from x import y", "import a.b", "import lost"]
            .iter().enumerate().map(|(i,s)| (3 + i as u32, s.to_string(), true)).collect(),
        ..Default::default()
    };
    let mut u = Units::default();
    let mut missed = BTreeMap::new();
    bind("m.py", &facts, &BTreeMap::new(), &mut u, &mut missed, mapping,
        |_, _, _, _| None, |name| name == "signal");
    assert_eq!(missed["sys.path.insert"], ["m.py:1", "m.py:2"]);
    assert_eq!(missed["relative import"], ["m.py:4 (.lib)"]);
    assert_eq!(missed["from import"], ["m.py:5 (x)"]);
    assert_eq!(missed["dotted import"], ["m.py:6 (a.b)"]);
    assert_eq!(missed["import"], ["m.py:7 (lost)"]);
    assert!(u.bindings.is_empty());
}

#[test]
fn package_owns_nested_import() {
    let facts = FileFacts { imports: vec![(1, "from api import work".into(), false)], ..Default::default() };
    let mut units = Units::default();
    units.folders.insert("pkg/src/api.py".into(), "pkg".into());
    bind("app.py", &facts, &BTreeMap::new(), &mut units, &mut BTreeMap::new(), mapping,
        |line, _, name, _| Some(ImportSite {
            file: "app.py".into(), line, name: name.into(), target: "pkg/src/api.py".into(),
        }), |_| false);
    assert_eq!(units.bindings["app.py"]["work"], ["pkg".into()].into());
}
