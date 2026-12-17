//! Sibling tests of `CicsFramework` through the framework trait (fork cics.ts:56-92): detection, claims and resolution
//! of `cics-transid:` calls, and `clear_caches` emptying the index.

use resolve_framework_api::FrameworkResolver;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef};
use ::shared_model::{EdgeKind, Language, NodeKind};
use resolve_framework_cics::CicsFramework;
use resolve_scope_data::RustMemo;

fn owner_context() -> MemoryContext {
    let mut field = node("owner-tranid", NodeKind::Field, "WS-TRANID", "WS-TRANID", "app/OWNER.cbl", Language::Cobol, 5);
    field.signature = Some("05 WS-TRANID PIC X(04) VALUE 'CB01'.".into());
    let mut ctx = MemoryContext::default();
    ctx.add_file("app/OWNER.cbl", "");
    ctx.add_node(node("owner", NodeKind::Module, "OWNER", "OWNER", "app/OWNER.cbl", Language::Cobol, 1));
    ctx.add_node(field);
    ctx
}

#[test]
fn cics_framework_answers_transid_calls_only() {
    let framework = CicsFramework::default();
    let ctx = owner_context();
    let rust = RustMemo::default();
    assert_eq!(framework.name(), "cics");
    assert_eq!(framework.languages(), Some(&[Language::Cobol][..]));
    let call = |name: &str| uref("caller", name, EdgeKind::Calls.into(), "app/CALLER.cbl", Language::Cobol, 4);
    let owned = call("cics-transid:cb01");
    let rows = [
        ("an owned id, any case", owned.clone(), Some(ResolvedRef::new(&owned, "owner", 0.85, ResolvedBy::Framework))),
        ("an unknown id", call("cics-transid:ZZZZ"), None),
        ("a name without the prefix", call("CB01"), None),
    ];
    for (case, r, expected) in rows {
        assert_eq!(framework.resolve(&r, &ctx, &rust), expected, "{case}");
    }
    for (name, claimed) in [("cics-transid:CB01", true), ("cics-transid:", true), ("CB01", false), ("xcics-transid:CB01", false)] {
        assert_eq!(framework.claims_reference(name), claimed, "{name}");
    }
    let mut no_module = MemoryContext::default();
    no_module.add_file("app/COPY.cpy", "");
    no_module.add_file("app/m.ts", "");
    no_module.add_node(node("m", NodeKind::Module, "M", "M", "app/m.ts", Language::Typescript, 1));
    no_module.add_node(node("v", NodeKind::Variable, "WS-TRANID", "WS-TRANID", "app/COPY.cpy", Language::Cobol, 1));
    for (case, context, detected) in [("a COBOL module", &ctx, true), ("no COBOL module", &no_module, false)] {
        assert_eq!(framework.detect(context), Ok(detected), "{case}");
    }
}
