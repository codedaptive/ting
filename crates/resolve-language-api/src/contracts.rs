//! The same observable boundaries for every language and the test resolver.

use super::*;
use resolve_base_model::types::ResolvedBy;
use shared_model::{EdgeKind, NodeKind};
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;

mod calls;
mod members;
mod scopes;

type Build<C> = fn(Vec<Node>, &[(&str, &str)], &[(&str, &str)]) -> C;

fn call(language: Language, name: &str, file: &str, line: u32) -> UnresolvedRef {
    let mut r = uref("caller", name, EdgeKind::Calls.into(), file, language, line);
    r.column = 0;
    r
}

fn method(language: Language, id: &str, qualified: &str, file: &str, line: u32) -> Node {
    let name = qualified.rsplit("::").next().unwrap();
    node(id, NodeKind::Method, name, qualified, file, language, line)
}

fn class(language: Language, name: &str, file: &str, line: u32) -> Node {
    node(name, NodeKind::Class, name, name, file, language, line)
}

/// Check registration, fallback behavior and decisions on indexed declarations and source files.
pub fn check<C: ResolutionContext>(
    resolver: &dyn LanguageResolver, languages: &[Language],
    build: Build<C>,
) {
    assert!(!languages.is_empty());
    assert_eq!(resolver.languages(), languages);
    let empty = build(vec![], &[], &[]);
    for (i, &language) in languages.iter().enumerate() {
        assert!(!languages[..i].contains(&language));
        let mut r = UnresolvedRef {
            from_node_id: "caller".into(), reference_name: "absent".into(),
            reference_kind: EdgeKind::References.into(), line: 1, column: 0,
            file_path: "src/file".into(), language, candidates: None, row_id: Some(17), name_tail: None,
        };
        assert_eq!(resolver.direct(&r, &empty), None);
        assert_eq!(resolver.before_name(&r, &empty), Decision::NotApplicable);
        assert_eq!(resolver.priority(&r, &empty), None);
        assert_eq!(resolver.scope(&r, &empty), None);
        let found = ResolvedRef::new(&r, "chosen", 0.85, ResolvedBy::QualifiedName);
        assert_eq!(resolver.finish(found.clone(), &r, &empty), found);
        assert_eq!(resolver.retarget(found.clone(), &r, &empty), found);
        let candidate = method(language, "other", "Other::run", "other", 1);
        let local = Node {
            kind: NodeKind::Function, file_path: r.file_path.clone(), name: r.reference_name.clone(),
            qualified_name: r.reference_name.clone(), ..candidate.clone()
        };
        for fuzzy in [false, true] {
            let rules = resolver.name_rules(&r, &empty, fuzzy);
            assert!(rules.admits.is_none_or(|accept| accept(&local)));
            if let Some(order) = rules.order {
                assert!(order(vec![]).is_empty());
                assert_eq!(order(vec![local.clone()]), [local.clone()]);
            }
        }
        assert!(resolver.conformances(&candidate, &empty).is_empty());
        assert!(resolver.typed_methods(vec![], "Other", &empty).is_empty());
        assert_eq!(resolver.typed_methods(vec![candidate.clone()], "Other", &empty), [candidate.clone()]);
        assert!(resolver.importable(&candidate, &empty));
        assert!(resolver.reachable(&candidate, &r, &empty));
        assert!(resolver.fuzzy_target(&candidate, &empty));
        assert!(!resolver.reaches("missing", &candidate, &empty));
        assert_eq!(resolver.classes(vec![candidate.clone()], "Other", &r, &empty, false), [candidate.clone()]);
        assert_eq!(resolver.methods(vec![candidate.clone()], true), [candidate.clone()]);
        assert!(resolver.ancestor(&candidate, "absent", &empty, true).flatten().is_none());
        assert_eq!(resolver.facade(&candidate, "absent", &empty), None);
        assert_eq!(resolver.instance("Other", "absent", &r, &empty), None);
        assert_eq!(resolver.type_site("widget", "CustomWidget", &r, &empty), Some((None, false)));
        assert!(resolver.in_scope(&candidate, &r, &empty));
        assert!(!resolver.primitive(&candidate, &r));
        assert!(!resolver.extension(&candidate, &r, &empty));
        assert_eq!(resolver.tie(vec![candidate.clone()], &r, &empty), Some(candidate.clone()));
        assert_eq!(resolver.tie(vec![], &r, &empty), None);
        let mut methods = vec![candidate.clone()];
        resolver.restrict(&mut methods, "absent", &r, &empty);
        assert_eq!(methods, [candidate.clone()]);
        assert!(resolver.exported(&candidate, &r.file_path, &empty));
        assert!(!resolver.recursive(&candidate, "absent", &r, &empty));
        assert!(!resolver.library("absent", "run", &r, &candidate));
        assert!(!resolver.imported("absent", &r, &empty));
        assert!(!resolver.binds("absent", &r, &empty));
        assert!(resolver.unnamed(&candidate, "absent", true, &r, &empty).flatten().is_none());
        r.reference_name = "widget.run".into();
        r.reference_kind = EdgeKind::Calls.into();
        let miss = Searches {
            binding_line: None,
            class: &|| None, typed: &|_, _| None, guess: &|_, _, _| None,
            by_class: &|_, _| None, capitalized: &|_, _| None, by_method: &|_, _| None,
        };
        assert_eq!(resolver.receiver(&r, &empty, &miss), None);
        let result = ResolvedRef::new(&r, "widget-run", 0.85, ResolvedBy::InstanceMethod);
        let hit = |owner: &str, name: &str| {
            assert_eq!((owner, name), ("widget", "run"));
            Some(result.clone())
        };
        let searches = Searches {
            binding_line: None,
            class: &|| Some(result.clone()), typed: &|o, n| Some(hit(o, n)),
            guess: &|o, n, dotted| { assert!(dotted); hit(o, n) },
            by_class: &hit, capitalized: &hit, by_method: &hit,
        };
        let graph = build(vec![method(language, "widget-run", "Widget::run", "widget", 1)], &[], &[]);
        assert_eq!(resolver.receiver(&r, &graph, &searches), Some(result));
        assert_eq!(resolver.allows_fuzzy(), matches!(language, Language::Swift | Language::Objc | Language::Rust
            | Language::Cfml | Language::Cfscript | Language::Cfquery | Language::Lua | Language::Luau
            | Language::Cobol | Language::Unknown));
        calls::check(resolver, language, build);
        members::check(resolver, language, build);
        scopes::check(resolver, language, build);
    }
}
