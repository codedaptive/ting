// codechi:test rit
use std::cell::RefCell;

use super::alias_may_name::alias_may_name;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};
use ::store::{StoreError, TopLevelSignatureReads};

#[derive(Default)]
struct CannedReads {
    signatures: Vec<String>,
    fail: bool,
    calls: RefCell<Vec<(Vec<NodeKind>, Vec<Language>, Vec<String>)>>,
}

impl TopLevelSignatureReads for CannedReads {
    fn top_level_signatures_mentioning(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<String>, StoreError> {
        self.calls.borrow_mut().push((
            kinds.to_vec(),
            languages.to_vec(),
            names.iter().map(|name| (*name).to_owned()).collect(),
        ));
        if self.fail {
            Err(StoreError::ReadOnly)
        } else {
            Ok(self.signatures.clone())
        }
    }
}

fn definition(name: &str, kind: NodeKind, language: Language) -> Node {
    node(name, kind, name, name, "a.ts", language, 1)
}

// Fork 4fdda779 src/resolution/const-alias-synthesizer.ts:40-41,61-62,230,242-254;
// src/resolution/synth-utils.ts:9; src/db/queries.ts:1750-1762.
#[test]
fn alias_gate() {
    let many = |count| {
        (0..count)
            .map(|i| definition(&format!("name{i}"), NodeKind::Function, Language::Typescript))
            .collect::<Vec<_>>()
    };
    let mut sixty_four_with_duplicate = many(64);
    sixty_four_with_duplicate.push(sixty_four_with_duplicate[0].clone());
    let rows = [
        ("65 distinct names", many(65), "", true, false),
        ("64 distinct names", many(64), "", false, true),
        ("duplicate does not cross limit", sixty_four_with_duplicate, "", false, true),
        ("signature hit", vec![definition("join", NodeKind::Function, Language::Typescript)], "= fns.join", true, true),
        // Today's producers always write the "= " prefix on a value; this input pins the contract that only a
        // "= …" signature counts (alias_may_name.rs:21-22).
        ("only a \"= …\" signature counts", vec![definition("join", NodeKind::Function, Language::Typescript)], "fns.join", false, true),
        ("substring only", vec![definition("join", NodeKind::Function, Language::Typescript)], "= fns.joiner", false, true),
        ("python", vec![definition("join", NodeKind::Function, Language::Python)], "= fns.join", false, false),
        ("class", vec![definition("join", NodeKind::Class, Language::Typescript)], "= fns.join", false, false),
        ("method", vec![definition("join", NodeKind::Method, Language::Javascript)], "= fns.join", true, true),
        ("component", vec![definition("join", NodeKind::Component, Language::Tsx)], "= fns.join", true, true),
        ("constant", vec![definition("join", NodeKind::Constant, Language::Jsx)], "= fns.join", true, true),
        ("variable", vec![definition("join", NodeKind::Variable, Language::Typescript)], "= fns.join", true, true),
    ];
    for (label, defined, signature, expected, asked) in rows {
        let reads = CannedReads { signatures: vec![signature.into()], ..Default::default() };
        assert_eq!(alias_may_name(&reads, &defined).unwrap(), expected, "{label}");
        let calls = reads.calls.borrow();
        assert_eq!(calls.len(), usize::from(asked), "{label}");
        if asked {
            let (kinds, languages, names) = &calls[0];
            assert_eq!(kinds, &[NodeKind::Constant, NodeKind::Variable], "{label}");
            assert_eq!(languages, &[Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx], "{label}");
            let mut names = names.clone();
            names.sort();
            let mut expected_names: Vec<String> = defined.iter().map(|n| n.name.clone()).collect();
            expected_names.sort();
            expected_names.dedup();
            assert_eq!(names, expected_names, "{label}");
        }
    }
    let reads = CannedReads { fail: true, ..Default::default() };
    let defined = [definition("join", NodeKind::Function, Language::Typescript)];
    assert!(matches!(alias_may_name(&reads, &defined), Err(StoreError::ReadOnly)), "store error");
    assert_eq!(reads.calls.borrow().len(), 1, "store error");
}
