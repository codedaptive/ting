use resolve_context_memory::MemoryContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef};
use resolve_language_fake::{LocalNames, call};
use shared_model::Language;

use resolve_language_api::Searches;
use resolve_receiver::match_receiver;

fn searches() -> Searches<'static> {
    Searches {
        binding_line: None,
        class: &|| None, typed: &|_, _| None, guess: &|_, _, _| None,
        by_class: &|_, _| None, capitalized: &|_, _| None, by_method: &|_, _| None,
    }
}

#[test]
fn priority_miss_stops_the_search() {
    let r = call("missing!", Language::Java);
    let result = match_receiver(&r, &MemoryContext::default(), Some(&LocalNames(r.language)), &searches(),
        &|| panic!("exact"), &|| panic!("fuzzy"));
    assert_eq!(result, None);
}

#[test]
fn ordinary_miss_permits_exact_but_empty_scope_skips_it() {
    for (name, expected) in [("plain", "exact"), ("@imported", "fuzzy")] {
        let r = call(name, Language::Java);
        let answer = match_receiver(&r, &MemoryContext::default(), Some(&LocalNames(r.language)), &searches(),
            &|| Some(ResolvedRef::new(&r, "exact", 0.9, ResolvedBy::ExactMatch)),
            &|| Some(ResolvedRef::new(&r, "fuzzy", 0.6, ResolvedBy::Fuzzy)));
        assert_eq!(answer.unwrap().target_node_id, expected);
    }
}

#[test]
fn absent_resolver_uses_class_search() {
    let r = call("A.run", Language::Java);
    let class = || Some(ResolvedRef::new(&r, "method", 0.85, ResolvedBy::QualifiedName));
    let search = Searches { class: &class, ..searches() };
    assert_eq!(match_receiver(&r, &MemoryContext::default(), None, &search,
        &|| panic!("exact"), &|| panic!("fuzzy")), class());
}

#[test]
fn member_search_respects_typed_decisions_and_class_policy() {
    use resolve_receiver::on_member;
    let r = call("widget.run", Language::Java);
    let found = |id| Some(ResolvedRef::new(&r, id, 0.85, ResolvedBy::InstanceMethod));
    let split = Some(("widget", "run", true));
    let search = Searches {
        typed: &|_, _| Some(None), class: &|| found("class"),
        guess: &|o, n, dotted| {
            assert_eq!((o, n, dotted), ("widget", "run", true));
            found("guess")
        }, ..searches()
    };
    assert_eq!(on_member(&search, split, true), None);
    assert_eq!(on_member(&search, Some(("widget", "run", false)), true), found("class"));
    assert_eq!(on_member(&search, None, true), found("class"));
    assert_eq!(on_member(&search, None, false), None);
    let typed = Searches { typed: &|_, _| Some(found("typed")), ..search };
    assert_eq!(on_member(&typed, split, true), found("typed"));
    let open = Searches { typed: &|_, _| None, ..typed };
    assert_eq!(on_member(&open, split, false), found("guess"));
    assert_eq!(on_member(&open, split, true), found("class"));
}
