use resolve_base_model::context::MemoryContext;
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
