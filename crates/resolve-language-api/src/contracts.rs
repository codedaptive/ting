//! The same observable boundaries for every language and the test resolver.

use super::*;
use resolve_base_model::context::MemoryContext;
use resolve_base_model::types::ResolvedBy;
use shared_model::{EdgeKind, NodeKind};

/// Check registration, unowned references, empty graphs and the identity of search results.
pub fn check(resolver: &dyn LanguageResolver, languages: &[Language]) {
    assert!(!languages.is_empty());
    assert_eq!(resolver.languages(), languages);
    let empty = MemoryContext::default();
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
        let candidate = Node {
            id: "other".into(), kind: NodeKind::Method, name: "run".into(), qualified_name: "Other::run".into(),
            file_path: "other".into(), language, start_line: 1, end_line: 1, start_column: 0, end_column: 0,
            docstring: None, signature: None, visibility: None, is_exported: None, is_async: None, is_static: None,
            is_abstract: None, decorators: None, type_parameters: None, return_type: None, updated_at: 0,
        };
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
        let split = Some(("widget", "run", true));
        let refusal = Searches { typed: &|_, _| Some(None), ..searches };
        assert_eq!(refusal.on_member(split, true), None);
        let class_only = Searches { guess: &|_, _, _| None, ..refusal };
        assert_eq!(class_only.on_member(Some(("widget", "run", false)), true), Some(result.clone()));
        assert_eq!(class_only.on_member(None, true), Some(result.clone()));
        assert_eq!(class_only.on_member(None, false), None);
        assert_eq!(resolver.receiver(&r, &empty, &searches), Some(result));
    }
}
