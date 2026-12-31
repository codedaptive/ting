// codechi:test rit
//! Sibling tests of `CicsFramework` through the framework trait (fork cics.ts:56-92): detection, claims and resolution
//! of `cics-transid:` calls, and `clear_caches` emptying the index.

use super::CicsFramework;
use crate::frameworks::FrameworkResolver;
use crate::rust::RustMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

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

#[test]
fn clear_caches_empties_the_index_and_the_next_lookup_rebuilds_it() {
    let framework = CicsFramework::default();
    let ctx = owner_context();
    let r = uref("caller", "cics-transid:CB01", EdgeKind::Calls.into(), "app/CALLER.cbl", Language::Cobol, 4);
    let rust = RustMemo::default();
    assert!(framework.resolve(&r, &ctx, &rust).is_some());
    assert!(framework.transids.lock().unwrap().is_some(), "a lookup builds the index");
    framework.clear_caches();
    assert!(framework.transids.lock().unwrap().is_none(), "clear_caches left the index");
    assert_eq!(framework.resolve(&r, &MemoryContext::default(), &rust), None, "the index is rebuilt from the new context");
}
