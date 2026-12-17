// codechi:test rit
//! `match_cfml_constructed_call`: the call shape, the component by name, the method by case, line span and supertype.

use super::match_cfml_constructed_call::match_cfml_constructed_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn span(kind: NodeKind, name: &str, qualified: &str, file: &str, start: u32, end: u32) -> Node {
    let mut n = node(&format!("{file}:{qualified}"), kind, name, qualified, file, Language::Cfml, start);
    n.end_line = end;
    n
}

fn class(file: &str, name: &str) -> Node {
    span(NodeKind::Class, name, &format!("{file}::{name}"), file, 1, 5)
}

fn method(file: &str, owner: &str, name: &str, line: u32) -> Node {
    span(NodeKind::Method, name, &format!("{owner}::{name}"), file, line, line)
}

type Answer = Option<Option<(String, ResolvedBy, f64)>>;

fn answer(ctx: &MemoryContext, name: &str) -> Answer {
    let r = uref("caller", name, EdgeKind::Calls.into(), "core/dao/Main.cfc", Language::Cfml, 3);
    match_cfml_constructed_call(&r, ctx).map(|found| found.map(|f| (f.target_node_id, f.resolved_by, f.confidence)))
}

/// A chain `cap/C0.cfc` extends `cap/C1.cfc` … extends `cap/C8.cfc`: `near` on C7 is the eighth component visited,
/// `deep` on C8 the ninth.
fn capped_chain() -> Vec<Node> {
    let mut chain: Vec<Node> = (0..9).map(|i| class(&format!("cap/C{i}.cfc"), &format!("C{i}"))).collect();
    chain.extend([method("cap/C7.cfc", "C7", "near", 2), method("cap/C8.cfc", "C8", "deep", 2)]);
    chain
}

#[test]
fn zut_match_cfml_constructed_call() {
    let ds = "core/beans/Datasource.cfc";
    let child = class("child/Child.cfc", "Child");
    let base = class("base/Base.cfc", "Base");
    let (a, b) = (class("loop/A.cfc", "A"), class("loop/B.cfc", "B"));
    let mut nodes = vec![
        class(ds, "Datasource"), method(ds, "Datasource", "init", 2), method(ds, "Datasource", "late", 7),
        class("other/Other.cfc", "Other"), method("other/Other.cfc", "Other", "$init", 2),
        class("x/Twin.cfc", "Twin"), method("x/Twin.cfc", "Twin", "init", 2),
        class("y/Twin.cfc", "Twin"), method("y/Twin.cfc", "Twin", "init", 2),
        child.clone(), base.clone(), method("base/Base.cfc", "Base", "save", 2), a.clone(), b.clone(),
    ];
    let chain = capped_chain();
    let links: Vec<(String, String)> = chain[..9].windows(2).map(|p| (p[0].id.clone(), p[1].id.clone())).collect();
    nodes.extend(chain);
    let ctx = context_of(nodes);
    for (from, to) in &links {
        ctx.record_supertype(from, to);
    }
    ctx.record_supertype(&child.id, &base.id);
    ctx.record_supertype(&a.id, &b.id);
    ctx.record_supertype(&b.id, &a.id);
    let found = |id: &str| Some(Some((id.to_string(), ResolvedBy::InstanceMethod, 0.9)));
    let cases: [(&str, &str, Answer); 11] = [
        ("method name compared without case", "core.beans.Datasource().INIT", found("core/beans/Datasource.cfc:Datasource::init")),
        ("bare component, the only one so named", "Other().$init", found("other/Other.cfc:Other::$init")),
        ("bare component written in another case", "oTHER().$init", found("other/Other.cfc:Other::$init")),
        ("bare component named twice elsewhere", "Twin().init", Some(None)),
        ("method a supertype has", "child.Child().save", found("base/Base.cfc:Base::save")),
        ("method outside the component's lines", "core.beans.Datasource().late", Some(None)),
        ("supertype cycle ends", "loop.A().missing", Some(None)),
        ("eighth component visited", "cap.C0().near", found("cap/C7.cfc:C7::near")),
        ("ninth component is past the cap", "cap.C0().deep", Some(None)),
        ("component must start with a letter", "1x().init", None),
        ("component path names nothing", "nowhere.Gone().init", Some(None)),
    ];
    for (case, name, expected) in cases {
        assert_eq!(answer(&ctx, name), expected, "{case}");
    }
}
