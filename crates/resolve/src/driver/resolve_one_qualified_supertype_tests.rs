// codechi:test rit
//! `resolve_one` on a qualified Swift inheritance entry (`class QC: Kit.Runner`), as the fork's extractor gives it: the
//! dotted path (fork swift-qualified-inheritance.test.ts a-d, g, h, whose end-to-end form waits on the kernel).

use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

const KIT: &str =
    "enum Kit {\n    protocol Runner {}\n    enum Inner {\n        protocol Deep {}\n    }\n}\n";
const USES: &str = "class QC: Kit.Runner {}\nstruct Y: Swift.Error {}\nclass Z: Foundation.Operation {}\nclass QD: Kit.Inner.Deep {}\n";

fn swift(id: &str, kind: NodeKind, qualified: &str, file: &str, start: u32, end: u32) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    let mut n = node(id, kind, name, qualified, file, Language::Swift, start);
    n.end_line = end;
    n
}

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/App/Kit.swift", KIT);
    ctx.add_file("Sources/App/Runner.swift", "protocol Runner {}\n");
    ctx.add_file("Sources/App/Errors.swift", "enum Error {}\n");
    ctx.add_file("Sources/App/Operation.swift", "class Operation {}\n");
    ctx.add_file("Sources/App/Uses.swift", USES);
    let k = "Sources/App/Kit.swift";
    let u = "Sources/App/Uses.swift";
    for n in [
        swift("kit", NodeKind::Enum, "Kit", k, 1, 6),
        swift("runner", NodeKind::Interface, "Kit::Runner", k, 2, 2),
        swift("inner", NodeKind::Enum, "Kit::Inner", k, 3, 5),
        swift("deep", NodeKind::Interface, "Kit::Inner::Deep", k, 4, 4),
        swift(
            "top",
            NodeKind::Interface,
            "Runner",
            "Sources/App/Runner.swift",
            1,
            1,
        ),
        swift(
            "error",
            NodeKind::Enum,
            "Error",
            "Sources/App/Errors.swift",
            1,
            1,
        ),
        swift(
            "operation",
            NodeKind::Class,
            "Operation",
            "Sources/App/Operation.swift",
            1,
            1,
        ),
        swift("qc", NodeKind::Class, "QC", u, 1, 1),
        swift("y", NodeKind::Struct, "Y", u, 2, 2),
        swift("z", NodeKind::Class, "Z", u, 3, 3),
        swift("qd", NodeKind::Class, "QD", u, 4, 4),
    ] {
        ctx.add_node(n);
    }
    ctx
}

fn target(ctx: &MemoryContext, from: &str, name: &str, line: u32) -> Option<String> {
    let resolver = ReferenceResolver::new(ctx);
    let mut r = uref(
        from,
        name,
        ReferenceKind::Edge(EdgeKind::Extends),
        "Sources/App/Uses.swift",
        Language::Swift,
        line,
    );
    r.column = 10;
    resolver.resolve_one(&r).map(|m| m.target_node_id)
}

#[test]
fn a_qualified_entry_lands_on_the_nested_type_on_its_path() {
    let ctx = project();
    assert_eq!(
        target(&ctx, "qc", "Kit.Runner", 1).as_deref(),
        Some("runner")
    );
    assert_eq!(
        target(&ctx, "qd", "Kit.Inner.Deep", 4).as_deref(),
        Some("deep")
    );
}

#[test]
fn a_module_qualified_entry_never_lands_on_a_project_namesake() {
    let ctx = project();
    assert_eq!(target(&ctx, "y", "Swift.Error", 2), None);
    assert_eq!(target(&ctx, "z", "Foundation.Operation", 3), None);
    assert_eq!(target(&ctx, "z", "Foundation.NSObject", 3), None);
}
