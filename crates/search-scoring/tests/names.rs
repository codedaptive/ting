//! Which terms identify a symbol and how strongly its spelling matches.
use search_scoring::*;
use shared_model::NodeKind;

#[test]
fn identifier_signals_exclude_a_sentence_capital() {
    for word in ["Screen", "object", "Écran"] {
        assert!(!is_distinctive_identifier(word));
    }
    for word in ["setLastEmail", "OrgUserStore", "user_store", "REST", "v2"] {
        assert!(is_distinctive_identifier(word));
    }
}

#[test]
fn the_first_applicable_name_bonus_wins() {
    for (name, q, expected) in [
        ("cachebuilder", "Cache Builder", 80),
        ("build", "CacheBuilder build", 60),
        ("abcd", "a", 18),
        ("getUserName", "user get", 15),
        ("myAuthService", "auth", 10),
        ("foo", "bar", 0),
    ] {
        assert_eq!(name_match_bonus(name, q), expected, "{name} vs {q}");
    }
}

#[test]
fn declarations_outrank_values_and_imports() {
    for kind in [NodeKind::Function, NodeKind::Class] {
        assert!(kind_bonus(kind) > kind_bonus(NodeKind::Variable));
        assert!(kind_bonus(kind) > kind_bonus(NodeKind::Import));
    }
}
