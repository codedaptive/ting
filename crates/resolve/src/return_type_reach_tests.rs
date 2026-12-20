// codechi:test zut
use std::collections::BTreeSet;

use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};
use crate::return_type_reach;

fn callable(language: Language, kind: NodeKind, qualified: &str, ret: Option<&str>) -> Node {
    let name = qualified.rsplit("::").next().unwrap();
    let mut result = node(qualified, kind, name, qualified, "factory", language, 1);
    result.return_type = ret.map(str::to_string);
    result
}

fn names(values: &[&str]) -> BTreeSet<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

struct Case {
    name: &'static str,
    before: Vec<Node>,
    after: Vec<Node>,
    indexed: Vec<Node>,
    supertype: bool,
    targets: &'static [&'static str],
    parked: &'static [&'static str],
    unknown: Vec<Language>,
}

#[test]
fn declared_return_type_reach() {
    use Language::*;
    use NodeKind::{Function, Method};
    let method = |lang, qualified, ret| callable(lang, Method, qualified, ret);
    let function = |lang, qualified, ret| callable(lang, Function, qualified, ret);
    let mut body_only = method(Swift, "Factory::make", Some("Alpha"));
    body_only.start_line = 5;
    let mut pascal_before = function(Pascal, "open", None);
    pascal_before.signature = Some("procedure open(a: Integer)".into());
    let mut pascal_after = pascal_before.clone();
    pascal_after.signature = Some("procedure open(a: String)".into());
    let mut cases = vec![
        Case { name: "swift changed return", before: vec![method(Swift, "Factory::make", Some("Alpha"))], after: vec![method(Swift, "Factory::make", Some("Beta"))], indexed: vec![method(Swift, "Alpha::run", None), method(Swift, "Alpha::stop", None), method(Swift, "Beta::run", None), method(Swift, "Beta::go", None), method(Swift, "Gamma::zap", None)], supertype: false, targets: &["go", "run", "stop"], parked: &["go", "run", "stop"], unknown: vec![] },
        Case { name: "body only", before: vec![method(Swift, "Factory::make", Some("Alpha"))], after: vec![body_only], indexed: vec![method(Swift, "Alpha::run", None)], supertype: false, targets: &[], parked: &[], unknown: vec![] },
        Case { name: "kotlin added", before: vec![], after: vec![function(Kotlin, "open", Some("Session"))], indexed: vec![method(Kotlin, "Session::close", None)], supertype: false, targets: &["close"], parked: &["close"], unknown: vec![] },
        Case { name: "rust self owner", before: vec![method(Rust, "Factory::make", Some("self"))], after: vec![method(Rust, "Factory::make", Some("Other"))], indexed: vec![method(Rust, "Factory::start", None), method(Rust, "Other::finish", None)], supertype: false, targets: &["finish", "make", "start"], parked: &["finish", "make", "start"], unknown: vec![] },
        Case { name: "swift supertype", before: vec![function(Swift, "make", Some("Alpha"))], after: vec![function(Swift, "make", Some("Beta"))], indexed: vec![method(Swift, "Base::ping", None)], supertype: true, targets: &["ping"], parked: &["ping"], unknown: vec![] },
        Case { name: "swift namesake", before: vec![method(Swift, "Factory::make", Some("Alpha"))], after: vec![method(Swift, "Factory::make", Some("Beta"))], indexed: vec![function(Swift, "make", Some("Delta")), method(Swift, "Delta::hop", None)], supertype: false, targets: &["hop"], parked: &["hop"], unknown: vec![] },
        Case { name: "pascal signature", before: vec![pascal_before], after: vec![pascal_after], indexed: vec![], supertype: false, targets: &[], parked: &[], unknown: vec![Pascal] },
        Case { name: "go bare declaration removed", before: vec![function(Go, "open", Some("Alpha"))], after: vec![function(Go, "open", None)], indexed: vec![], supertype: false, targets: &[], parked: &[], unknown: vec![Go] },
        Case { name: "go method", before: vec![method(Go, "Store::open", Some("Alpha"))], after: vec![method(Go, "Store::open", Some("Beta"))], indexed: vec![method(Go, "Alpha::old", None), method(Go, "Beta::new", None)], supertype: false, targets: &["new", "old"], parked: &["new", "old"], unknown: vec![] },
        Case { name: "objc receiver class", before: vec![method(Objc, "Factory::make", Some("Alpha"))], after: vec![method(Objc, "Factory::make", None)], indexed: vec![method(Objc, "Factory::run", None)], supertype: false, targets: &["make", "run"], parked: &["make", "run"], unknown: vec![] },
        Case { name: "python declared ignored", before: vec![function(Python, "make", Some("Alpha"))], after: vec![function(Python, "make", Some("Beta"))], indexed: vec![method(Python, "Beta::run", None)], supertype: false, targets: &[], parked: &[], unknown: vec![] },
    ];
    for (name, language) in [("cpp", Cpp), ("dart", Dart), ("vbnet", Vbnet), ("c", C)] {
        cases.push(Case { name, before: vec![function(language, "make", Some("Alpha"))], after: vec![function(language, "make", Some("Beta"))], indexed: vec![], supertype: false, targets: &[], parked: &[], unknown: vec![language] });
    }
    for case in cases {
        let mut ctx = MemoryContext::default();
        ctx.add_file("factory", "");
        for indexed in case.indexed { ctx.add_node(indexed); }
        for indexed in &case.after { ctx.add_node(indexed.clone()); }
        if case.supertype {
            ctx.add_node(node("Beta", NodeKind::Class, "Beta", "Beta", "types", Swift, 1));
            ctx.add_node(node("Base", NodeKind::Class, "Base", "Base", "types", Swift, 1));
            ctx.record_supertype("Beta", "Base");
        }
        let got = return_type_reach(&ctx, "factory", &case.before, &case.after, None);
        assert_eq!(got.target_names, names(case.targets), "{}: targets", case.name);
        assert_eq!(got.parked_keys, names(case.parked), "{}: parked", case.name);
        assert_eq!(got.unknown, case.unknown.into_iter().collect(), "{}: unknown", case.name);
    }
}
