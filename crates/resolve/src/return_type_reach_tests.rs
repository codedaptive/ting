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
    files: Vec<(&'static str, String)>,
    before_text: Option<&'static str>,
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
    let signed = |lang, signature: &str| {
        let mut make = function(lang, "make", None);
        make.signature = Some(signature.into());
        if lang == Python {
            make.file_path = "factory.py".into();
            make.start_line = 5;
            make.end_line = 5;
        }
        make
    };
    let go_method = |signature: &str| {
        let mut open = method(Go, "Store::open", None);
        open.signature = Some(signature.into());
        open
    };
    let base_method = |signature: &str| {
        let mut make = method(Python, "Base::make", None);
        make.file_path = "factory.py".into();
        make.start_line = 6;
        make.end_line = 6;
        make.signature = Some(signature.into());
        make
    };
    let classes = "class Alpha:\n    def run(self): pass\nclass Beta:\n    def go(self): pass\n";
    let local = |definition: &str| vec![("factory.py", format!("{classes}{definition}\n"))];
    let python_classes = |path: &str| vec![
        node("a", NodeKind::Class, "Alpha", "Alpha", path, Python, 1),
        node("r", Method, "run", "Alpha::run", path, Python, 2),
        node("b", NodeKind::Class, "Beta", "Beta", path, Python, 3),
        node("g", Method, "go", "Beta::go", path, Python, 4),
    ];
    let base_classes = || {
        let mut indexed = python_classes("factory.py");
        indexed.push(node("base", NodeKind::Class, "Base", "Base", "factory.py", Python, 5));
        indexed
    };
    let imported = "from types_local import Alpha\ndef make() -> Alpha: ...";
    let alpha_factory = |line| {
        let mut make = signed(Python, "() -> Alpha");
        make.start_line = line;
        make.end_line = line;
        make
    };
    let imported_files = |text: &str| vec![("factory.py", text.into()), ("types_local.py", classes.into())];
    let mut both_modules = python_classes("types_local.py");
    both_modules.push(node("other-a", NodeKind::Class, "Alpha", "Alpha", "other.py", Python, 1));
    let repointed = |text: &str| {
        let mut files = imported_files(text);
        files.push(("other.py", "class Alpha: pass\n".into()));
        files
    };
    let mut cases = vec![
        Case { name: "swift changed return", before: vec![method(Swift, "Factory::make", Some("Alpha"))], after: vec![method(Swift, "Factory::make", Some("Beta"))], indexed: vec![method(Swift, "Alpha::run", None), method(Swift, "Alpha::stop", None), method(Swift, "Beta::run", None), method(Swift, "Beta::go", None), method(Swift, "Gamma::zap", None)], files: vec![], before_text: None, supertype: false, targets: &["go", "run", "stop"], parked: &["go", "run", "stop"], unknown: vec![] },
        Case { name: "body only", before: vec![method(Swift, "Factory::make", Some("Alpha"))], after: vec![body_only], indexed: vec![method(Swift, "Alpha::run", None)], files: vec![], before_text: None, supertype: false, targets: &[], parked: &[], unknown: vec![] },
        Case { name: "kotlin added", before: vec![], after: vec![function(Kotlin, "open", Some("Session"))], indexed: vec![method(Kotlin, "Session::close", None)], files: vec![], before_text: None, supertype: false, targets: &["close"], parked: &["close"], unknown: vec![] },
        Case { name: "rust self owner", before: vec![method(Rust, "Factory::make", Some("self"))], after: vec![method(Rust, "Factory::make", Some("Other"))], indexed: vec![method(Rust, "Factory::start", None), method(Rust, "Other::finish", None)], files: vec![], before_text: None, supertype: false, targets: &["finish", "make", "start"], parked: &["finish", "make", "start"], unknown: vec![] },
        Case { name: "swift supertype", before: vec![function(Swift, "make", Some("Alpha"))], after: vec![function(Swift, "make", Some("Beta"))], indexed: vec![method(Swift, "Base::ping", None)], files: vec![], before_text: None, supertype: true, targets: &["ping"], parked: &["ping"], unknown: vec![] },
        Case { name: "swift namesake", before: vec![method(Swift, "Factory::make", Some("Alpha"))], after: vec![method(Swift, "Factory::make", Some("Beta"))], indexed: vec![function(Swift, "make", Some("Delta")), method(Swift, "Delta::hop", None)], files: vec![], before_text: None, supertype: false, targets: &["hop"], parked: &["hop"], unknown: vec![] },
        Case { name: "pascal signature", before: vec![pascal_before], after: vec![pascal_after], indexed: vec![], files: vec![], before_text: None, supertype: false, targets: &[], parked: &[], unknown: vec![Pascal] },
        Case { name: "go bare declaration removed", before: vec![function(Go, "open", Some("Alpha"))], after: vec![function(Go, "open", None)], indexed: vec![], files: vec![], before_text: None, supertype: false, targets: &[], parked: &[], unknown: vec![Go] },
        Case { name: "go method", before: vec![method(Go, "Store::open", Some("Alpha"))], after: vec![method(Go, "Store::open", Some("Beta"))], indexed: vec![method(Go, "Alpha::old", None), method(Go, "Beta::new", None)], files: vec![], before_text: None, supertype: false, targets: &["new", "old"], parked: &["new", "old"], unknown: vec![] },
        Case { name: "objc receiver class", before: vec![method(Objc, "Factory::make", Some("Alpha"))], after: vec![method(Objc, "Factory::make", None)], indexed: vec![method(Objc, "Factory::run", None)], files: vec![], before_text: None, supertype: false, targets: &["make", "run"], parked: &["make", "run"], unknown: vec![] },
        Case {
            name: "python annotated return",
            before: vec![signed(Python, "() -> Alpha")],
            after: vec![signed(Python, "() -> Beta")],
            indexed: python_classes("factory.py"),
            files: local("def make() -> Beta: pass"), before_text: None, supertype: false,
            targets: &["go", "run"], parked: &["go", "run"], unknown: vec![],
        },
        Case {
            name: "python annotation removed",
            before: vec![signed(Python, "() -> Alpha")],
            after: vec![signed(Python, "()")],
            indexed: python_classes("factory.py"),
            files: local("def make(): pass"), before_text: None, supertype: false,
            targets: &[], parked: &[], unknown: vec![Python],
        },
        Case {
            name: "python annotation added",
            before: vec![signed(Python, "()")],
            after: vec![signed(Python, "() -> Alpha")],
            indexed: python_classes("factory.py"),
            files: local("def make() -> Alpha: pass"), before_text: None, supertype: false,
            targets: &[], parked: &[], unknown: vec![Python],
        },
        Case {
            name: "python old import removed",
            before: vec![signed(Python, "() -> Alpha")],
            after: vec![signed(Python, "() -> Beta")],
            indexed: python_classes("types_local.py"),
            files: vec![
                ("factory.py", "from types_local import Beta\n\n\n\ndef make() -> Beta: pass\n".into()),
                ("types_local.py", classes.into()),
            ],
            before_text: Some("from types_local import Alpha, Beta\n\n\n\ndef make() -> Alpha: pass\n"),
            supertype: false,
            targets: &["go"], parked: &["go"], unknown: vec![Python],
        },
        Case {
            name: "python annotation changed, old import repointed",
            before: vec![signed(Python, "() -> Alpha")],
            after: vec![signed(Python, "() -> Beta")],
            indexed: both_modules.clone(),
            files: vec![
                ("factory.py", "from other import Alpha\nfrom types_local import Beta\n\n\n\ndef make() -> Beta: pass\n".into()),
                ("types_local.py", classes.into()),
                ("other.py", "class Alpha: pass\n".into()),
            ],
            before_text: Some("from types_local import Alpha, Beta\n\n\n\ndef make() -> Alpha: pass\n"),
            supertype: false,
            targets: &["go"], parked: &["go"], unknown: vec![Python],
        },
        Case {
            name: "python annotation unchanged, import removed",
            before: vec![alpha_factory(2)], after: vec![alpha_factory(1)],
            indexed: python_classes("types_local.py"),
            files: imported_files("def make() -> Alpha: ..."),
            before_text: Some(imported), supertype: false,
            targets: &[], parked: &[], unknown: vec![Python],
        },
        Case {
            name: "python annotation unchanged, import repointed",
            before: vec![alpha_factory(2)], after: vec![alpha_factory(2)],
            indexed: both_modules.clone(), files: repointed("from other import Alpha\ndef make() -> Alpha: ..."),
            before_text: Some(imported), supertype: false,
            targets: &[], parked: &[], unknown: vec![Python],
        },
        Case {
            name: "python annotation unchanged, parenthesised import repointed",
            before: vec![alpha_factory(4)], after: vec![alpha_factory(4)],
            indexed: both_modules.clone(), files: repointed("from other import (\n    Alpha,\n)\ndef make() -> Alpha: ..."),
            before_text: Some("from types_local import (\n    Alpha,\n)\ndef make() -> Alpha: ..."), supertype: false,
            targets: &[], parked: &[], unknown: vec![Python],
        },
        Case {
            name: "python annotation unchanged, backslash import repointed",
            before: vec![alpha_factory(3)], after: vec![alpha_factory(3)],
            indexed: both_modules.clone(), files: repointed("from other import \\\n    Alpha\ndef make() -> Alpha: ..."),
            before_text: Some("from types_local import \\\n    Alpha\ndef make() -> Alpha: ..."), supertype: false,
            targets: &[], parked: &[], unknown: vec![Python],
        },
        Case {
            name: "python annotation changed, parenthesised old import repointed",
            before: vec![alpha_factory(5)], after: vec![signed(Python, "() -> Beta")],
            indexed: both_modules,
            files: repointed("from other import (\n    Alpha,\n)\nfrom types_local import Beta\ndef make() -> Beta: ..."),
            before_text: Some("from types_local import (\n    Alpha,\n)\nfrom types_local import Beta\ndef make() -> Alpha: ..."),
            supertype: false,
            targets: &["go"], parked: &["go"], unknown: vec![Python],
        },
        Case {
            name: "python annotation unchanged, duplicate import removed",
            before: vec![alpha_factory(3)], after: vec![alpha_factory(2)],
            indexed: python_classes("types_local.py"), files: imported_files(imported),
            before_text: Some("from types_local import Alpha\nfrom types_local import Alpha\ndef make() -> Alpha: ..."),
            supertype: false,
            targets: &[], parked: &[], unknown: vec![Python],
        },
        Case {
            name: "python annotation unchanged, star import removed",
            before: vec![alpha_factory(3)], after: vec![alpha_factory(2)],
            indexed: python_classes("types_local.py"), files: imported_files(imported),
            before_text: Some("from types_local import *\nfrom types_local import Alpha\ndef make() -> Alpha: ..."),
            supertype: false,
            targets: &[], parked: &[], unknown: vec![Python],
        },
        Case {
            name: "python annotation unchanged, imports unchanged",
            before: vec![alpha_factory(2)], after: vec![alpha_factory(3)],
            indexed: python_classes("types_local.py"),
            files: imported_files("from types_local import Alpha\n\ndef make() -> Alpha: return Alpha()"),
            before_text: Some(imported), supertype: false,
            targets: &[], parked: &[], unknown: vec![],
        },
        Case {
            name: "python annotation unchanged, no before text",
            before: vec![alpha_factory(2)], after: vec![alpha_factory(2)],
            indexed: python_classes("types_local.py"), files: imported_files(imported),
            before_text: None, supertype: false,
            targets: &[], parked: &[], unknown: vec![Python],
        },
        Case {
            name: "python self inherited",
            before: vec![base_method("(self) -> Self")],
            after: vec![base_method("(self) -> Alpha")],
            indexed: base_classes(),
            files: local("class Base:\n    def make(self) -> Alpha: pass"),
            before_text: None, supertype: false,
            targets: &["run"], parked: &["run"], unknown: vec![Python],
        },
        Case {
            name: "python self only on new side",
            before: vec![base_method("(self) -> Alpha")],
            after: vec![base_method("(self) -> Self")],
            indexed: base_classes(),
            files: local("class Base:\n    def make(self) -> Self: pass"),
            before_text: None, supertype: false,
            targets: &["run"], parked: &["run"], unknown: vec![Python],
        },
        Case {
            name: "go method chained signature result",
            before: vec![go_method("() []Alpha")],
            after: vec![go_method("() []Beta")],
            indexed: vec![], files: vec![], before_text: None, supertype: false,
            targets: &[], parked: &[], unknown: vec![Go],
        },
        Case {
            name: "go bare declaration gained",
            before: vec![function(Go, "open", None)],
            after: vec![function(Go, "open", Some("Beta"))],
            indexed: vec![], files: vec![], before_text: None, supertype: false,
            targets: &[], parked: &[], unknown: vec![Go],
        },
        Case {
            name: "pascal return changed",
            before: vec![function(Pascal, "open", Some("Alpha"))],
            after: vec![function(Pascal, "open", Some("Beta"))],
            indexed: vec![], files: vec![], before_text: None, supertype: false,
            targets: &[], parked: &[], unknown: vec![Pascal],
        },
        Case {
            name: "go chained signature result",
            before: vec![signed(Go, "() []Alpha")],
            after: vec![signed(Go, "() []Beta")],
            indexed: vec![], files: vec![], before_text: None, supertype: false,
            targets: &[], parked: &[], unknown: vec![Go],
        },
    ];
    for (name, language) in [("cpp", Cpp), ("dart", Dart), ("vbnet", Vbnet), ("c", C)] {
        cases.push(Case { name, before: vec![function(language, "make", Some("Alpha"))], after: vec![function(language, "make", Some("Beta"))], indexed: vec![], files: vec![], before_text: None, supertype: false, targets: &[], parked: &[], unknown: vec![language] });
    }
    for case in cases {
        let mut ctx = MemoryContext::default();
        let path = &case.after[0].file_path;
        if case.files.is_empty() {
            ctx.add_file(path, "");
        }
        for (file, text) in case.files {
            ctx.add_file(file, &text);
        }
        for indexed in case.indexed { ctx.add_node(indexed); }
        for indexed in &case.after { ctx.add_node(indexed.clone()); }
        if case.supertype {
            ctx.add_node(node("Beta", NodeKind::Class, "Beta", "Beta", "types", Swift, 1));
            ctx.add_node(node("Base", NodeKind::Class, "Base", "Base", "types", Swift, 1));
            ctx.record_supertype("Beta", "Base");
        }
        let got = return_type_reach(&ctx, path, &case.before, &case.after, case.before_text);
        assert_eq!(got.target_names, names(case.targets), "{}: targets", case.name);
        assert_eq!(got.parked_keys, names(case.parked), "{}: parked", case.name);
        assert_eq!(got.unknown, case.unknown.into_iter().collect(), "{}: unknown", case.name);
    }
}
