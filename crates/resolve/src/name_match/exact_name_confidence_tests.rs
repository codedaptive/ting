// codechi:test rit
use super::exact_name_confidence::exact_name_confidence;
use ::resolve_base::{context::MemoryContext, test_support::{node, uref}};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn func(id: &str, qn: &str, file: &str) -> Node {
    node(id, NodeKind::Function, "run", qn, file, Language::Typescript, 1)
}

fn weigh(best: usize, candidates: &[Node], file: &str) -> f64 {
    let r = uref("caller", "run", EdgeKind::Calls.into(), file, Language::Typescript, 5);
    let refs: Vec<&Node> = candidates.iter().collect();
    exact_name_confidence(refs[best], &r, &refs, &MemoryContext::default())
}

#[test]
fn zut_cpp_ranking_confidence_weighs_linked_candidates_as_well_as_objc() {
    let candidates = [
        node("near", NodeKind::Function, "run", "util::run", "src/near/util.h", Language::Objc, 1),
        node("far", NodeKind::Function, "run", "util::run", "other/util.h", Language::Objc, 1),
        node("c-decoy", NodeKind::Function, "run", "other::run", "third/other.h", Language::C, 1),
    ];
    let r = uref("caller", "run", EdgeKind::Calls.into(), "src/near/main.m", Language::Objc, 5);
    let refs: Vec<&Node> = candidates.iter().collect();
    assert_eq!(exact_name_confidence(&candidates[0], &r, &refs, &MemoryContext::default()), 0.7);
}

// Fork name-matcher.ts:14763-14766, Rust exact_name_confidence.rs:27-36.
#[test]
fn exact_name_confidence_tests() {
    let rows = [
        ("decisive same file", 0, "src/app.ts", [func("own", "run", "src/app.ts"), func("other", "lib::run", "lib/lib.ts")], 0.9),
        ("closest copy", 0, "lib/a/main.ts", [func("near", "util::run", "lib/a/util.ts"), func("far", "util::run", "vendor/b/util.ts")], 0.8),
        ("near directory", 0, "a/b/main.ts", [func("near", "x::run", "a/b/x.ts"), func("far", "y::run", "z/y.ts")], 0.7),
        ("distant directory", 1, "a/b/main.ts", [func("near", "x::run", "a/b/x.ts"), func("far", "y::run", "z/y.ts")], 0.4),
    ];
    for (case, best, file, candidates, expected) in rows {
        assert_eq!(weigh(best, &candidates, file), expected, "{case}");
    }
}
