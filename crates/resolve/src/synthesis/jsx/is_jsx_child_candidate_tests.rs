// codechi:test rit
use super::is_jsx_child_candidate::is_jsx_child_candidate;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork 4fdda779 src/resolution/callback-synthesizer.ts:64,2033-2034,2047-2057.
#[test]
fn jsx_child_candidates() {
    for (kind, name, language, expected) in [
        (NodeKind::Component, "team", Language::Typescript, true),
        (NodeKind::Function, "Team", Language::Typescript, true),
        (NodeKind::Class, "Team", Language::Typescript, true),
        (NodeKind::Function, "team", Language::Typescript, false),
        (NodeKind::Function, "Ärger", Language::Typescript, false),
        (NodeKind::Method, "Team", Language::Typescript, false),
        (NodeKind::Variable, "Team", Language::Typescript, false),
        (NodeKind::Function, "Team", Language::Python, false),
        (NodeKind::Component, "Team", Language::Vue, false),
        (NodeKind::Function, "Team", Language::Javascript, true),
        (NodeKind::Function, "Team", Language::Tsx, true),
        (NodeKind::Function, "Team", Language::Jsx, true),
    ] {
        let n = node("id", kind, name, name, "a.ts", language, 1);
        assert_eq!(is_jsx_child_candidate(&n), expected, "{kind:?} {name} {language:?}");
    }
}
