//! The project of the fork's `__tests__/graph.test.ts` (base.ts, derived.ts, utils.ts, main.ts), as the graph its
//! TypeScript extraction and resolution produce: file nodes containing their symbols, classes containing their
//! members, the cross-file `extends`, `implements`, `calls` and `instantiates` edges, and each file's `imports`
//! edges onto its own import declarations.

use shared_model::Edge;
use shared_model::EdgeKind as E;
use shared_model::FileRecord;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind as K;

use super::rows::{edge, file};
use shared_model::fixtures::node;

/// Build the four-file traversal fixture using the supplied reader.
pub fn graph_fixture<R>(make: impl FnOnce(Vec<Node>, Vec<Edge>, Vec<FileRecord>) -> R) -> R {
    let (nodes, edges, files) = graph_fixture_rows();
    make(nodes, edges, files)
}

/// The rows of `graph_fixture`, for a reader other than `InMemoryGraph` to hold the same graph.
fn graph_fixture_rows() -> (Vec<Node>, Vec<Edge>, Vec<FileRecord>) {
    let ts = Language::Typescript;
    let n = |id: &str, kind, name: &str, qn: &str, path: &str, line| {
        let mut node = node(id, kind, name, qn, path, ts, line);
        node.is_exported = Some(matches!(kind, K::Class | K::Interface | K::Function) && name != "unusedHelper");
        node
    };
    let nodes = vec![
        n("file:base", K::File, "base.ts", "src/base.ts", "src/base.ts", 1),
        n("class:BaseClass", K::Class, "BaseClass", "BaseClass", "src/base.ts", 2),
        n("prop:BaseClass.value", K::Property, "value", "BaseClass::value", "src/base.ts", 3),
        n("method:BaseClass.constructor", K::Method, "constructor", "BaseClass::constructor", "src/base.ts", 5),
        n("method:BaseClass.getValue", K::Method, "getValue", "BaseClass::getValue", "src/base.ts", 9),
        n("iface:Printable", K::Interface, "Printable", "Printable", "src/base.ts", 14),
        n("method:Printable.print", K::Method, "print", "Printable::print", "src/base.ts", 15),
        n("file:derived", K::File, "derived.ts", "src/derived.ts", "src/derived.ts", 1),
        n("import:derived.base", K::Import, "./base", "./base", "src/derived.ts", 2),
        n("class:DerivedClass", K::Class, "DerivedClass", "DerivedClass", "src/derived.ts", 4),
        n("prop:DerivedClass.name", K::Property, "name", "DerivedClass::name", "src/derived.ts", 5),
        n(
            "method:DerivedClass.constructor",
            K::Method,
            "constructor",
            "DerivedClass::constructor",
            "src/derived.ts",
            7,
        ),
        n("method:DerivedClass.print", K::Method, "print", "DerivedClass::print", "src/derived.ts", 12),
        n("method:DerivedClass.getName", K::Method, "getName", "DerivedClass::getName", "src/derived.ts", 16),
        n("file:utils", K::File, "utils.ts", "src/utils.ts", "src/utils.ts", 1),
        n("fn:formatValue", K::Function, "formatValue", "formatValue", "src/utils.ts", 2),
        n("fn:processValue", K::Function, "processValue", "processValue", "src/utils.ts", 6),
        n("fn:doubleValue", K::Function, "doubleValue", "doubleValue", "src/utils.ts", 11),
        n("fn:unusedHelper", K::Function, "unusedHelper", "unusedHelper", "src/utils.ts", 16),
        n("file:main", K::File, "main.ts", "src/main.ts", "src/main.ts", 1),
        n("import:main.derived", K::Import, "./derived", "./derived", "src/main.ts", 2),
        n("import:main.utils", K::Import, "./utils", "./utils", "src/main.ts", 3),
        n("fn:main", K::Function, "main", "main", "src/main.ts", 5),
    ];
    let c = |s: &str, t: &str| edge(s, t, E::Contains, None);
    let edges = vec![
        c("file:base", "class:BaseClass"),
        c("class:BaseClass", "prop:BaseClass.value"),
        c("class:BaseClass", "method:BaseClass.constructor"),
        c("class:BaseClass", "method:BaseClass.getValue"),
        c("file:base", "iface:Printable"),
        c("iface:Printable", "method:Printable.print"),
        c("file:derived", "import:derived.base"),
        c("file:derived", "class:DerivedClass"),
        c("class:DerivedClass", "prop:DerivedClass.name"),
        c("class:DerivedClass", "method:DerivedClass.constructor"),
        c("class:DerivedClass", "method:DerivedClass.print"),
        c("class:DerivedClass", "method:DerivedClass.getName"),
        c("file:utils", "fn:formatValue"),
        c("file:utils", "fn:processValue"),
        c("file:utils", "fn:doubleValue"),
        c("file:utils", "fn:unusedHelper"),
        c("file:main", "import:main.derived"),
        c("file:main", "import:main.utils"),
        c("file:main", "fn:main"),
        edge("file:derived", "import:derived.base", E::Imports, Some(2)),
        edge("file:main", "import:main.derived", E::Imports, Some(2)),
        edge("file:main", "import:main.utils", E::Imports, Some(3)),
        edge("class:DerivedClass", "class:BaseClass", E::Extends, Some(4)),
        edge("class:DerivedClass", "iface:Printable", E::Implements, Some(4)),
        edge("method:DerivedClass.print", "method:DerivedClass.getName", E::Calls, Some(13)),
        edge("method:DerivedClass.print", "method:BaseClass.getValue", E::Calls, Some(13)),
        edge("fn:processValue", "fn:formatValue", E::Calls, Some(7)),
        edge("fn:main", "class:DerivedClass", E::Instantiates, Some(6)),
        edge("fn:main", "method:DerivedClass.print", E::Calls, Some(7)),
        edge("fn:main", "fn:processValue", E::Calls, Some(9)),
        edge("fn:main", "fn:doubleValue", E::Calls, Some(9)),
        edge("fn:main", "method:BaseClass.getValue", E::Calls, Some(9)),
    ];
    let files = ["src/base.ts", "src/derived.ts", "src/utils.ts", "src/main.ts"].iter().map(|p| file(p, ts)).collect();
    (nodes, edges, files)
}
