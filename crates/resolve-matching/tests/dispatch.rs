use resolve_base_model::context::MemoryContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef};
use resolve_language_fake::{LocalNames, call};
use shared_model::Language;

use resolve_matching::match_reference;

#[test]
fn first_owner_can_refuse_before_qualified_lookup() {
    let r = call(".missing", Language::Java);
    let graph = MemoryContext::default();
    let found = match_reference(&r, &graph, &[&LocalNames(Language::Go), &LocalNames(Language::Java)],
        &|| panic!("qualified"), &|_, _, _| panic!("receiver"), &|result| result);
    assert!(found.is_none());
}

#[test]
fn qualified_hit_skips_receiver_and_still_crosses_gate() {
    let r = call("name", Language::Java);
    let found = match_reference(&r, &MemoryContext::default(), &[],
        &|| Some(ResolvedRef::new(&r, "target", 0.85, ResolvedBy::QualifiedName)),
        &|_, _, _| panic!("receiver"), &|result| {
            assert_eq!(result.unwrap().target_node_id, "target");
            None
        });
    assert!(found.is_none());
}

#[test]
fn missing_registration_still_uses_common_searches() {
    for (language, fuzzy) in [(Language::Swift, true), (Language::Go, false)] {
        let r = call("unclaimed", language);
        let answer = ResolvedRef::new(&r, "target", 0.85, ResolvedBy::QualifiedName);
        let found = match_reference(&r, &MemoryContext::default(), &[&LocalNames(Language::Java)],
            &|| None, &|rule, binding, allow| {
                assert!(rule.is_none());
                assert_eq!(binding, None);
                assert_eq!(allow, fuzzy);
                Some(answer.clone())
            }, &|result| result);
        assert_eq!(found, Some(answer));
    }
}
