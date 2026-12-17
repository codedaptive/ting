use super::*;

fn sample(path: &str, language: Language, expected: &[(&str, &str, u32, u32)]) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extract-golden/tests/extract/fixtures/walker_tsjs");
    let source = std::fs::read_to_string(root.join(path)).unwrap();
    let r = walk(path, &source, language);
    let mut actual: Vec<_> = r.nodes.iter().filter(|n| n.kind != NodeKind::File).map(|n| (n.kind.as_str(), n.name.as_str(), n.start_line, n.end_line)).collect();
    actual.sort();
    let mut expected = expected.to_vec();
    expected.sort();
    assert_eq!(actual, expected);
}

// extraction.test.ts:706
#[test]
fn walker_fallback_ts_sample_vanilla() {
    sample("src/vanilla.ts", Language::Typescript, &[
        ("type_alias", "SetStateInternal", 1, 7),
        ("interface", "StoreApi", 9, 14),
        ("property", "setState", 10, 10),
        ("property", "getState", 11, 11),
        ("property", "getInitialState", 12, 12),
        ("property", "subscribe", 13, 13),
        ("type_alias", "ExtractState", 16, 16),
        ("type_alias", "Get", 18, 18),
        ("type_alias", "Mutate", 20, 26),
        ("type_alias", "StateCreator", 28, 37),
        ("property", "$$storeMutators", 37, 37),
        ("interface", "StoreMutators", 40, 40),
        ("type_alias", "StoreMutatorIdentifier", 41, 41),
        ("type_alias", "CreateStore", 43, 51),
        ("type_alias", "CreateStoreImpl", 53, 58),
        ("function", "createStoreImpl", 60, 97),
        ("function", "setState", 66, 81),
        ("function", "getState", 83, 83),
        ("function", "getInitialState", 85, 86),
        ("function", "subscribe", 88, 92),
        ("constant", "createStore", 99, 100),
    ]);
}

// Fork 4fdda779 database, src/react.ts.
#[test]
fn walker_fallback_ts_sample_react() {
    sample("src/react.ts", Language::Typescript, &[
        ("import", "react", 1, 1),
        ("import", "./vanilla.ts", 2, 2),
        ("import", "./vanilla.ts", 3, 9),
        ("type_alias", "ReadonlyStoreApi", 11, 14),
        ("function", "identity", 16, 16),
        ("function", "useStore", 26, 37),
        ("type_alias", "UseBoundStore", 39, 42),
        ("type_alias", "Create", 44, 51),
        ("function", "createImpl", 53, 61),
        ("function", "useBoundStore", 56, 56),
        ("constant", "create", 63, 64),
    ]);
}

// Fork 4fdda779 database, src/traditional.ts.
#[test]
fn walker_fallback_ts_sample_traditional() {
    sample("src/traditional.ts", Language::Typescript, &[
        ("import", "react", 1, 1),
        ("import", "use-sync-external-store/shim/with-selector", 2, 2),
        ("import", "./vanilla.ts", 3, 3),
        ("import", "./vanilla.ts", 4, 10),
        ("type_alias", "ReadonlyStoreApi", 14, 17),
        ("function", "identity", 19, 19),
        ("function", "useStoreWithEqualityFn", 31, 45),
        ("type_alias", "UseBoundStoreWithEqualityFn", 47, 53),
        ("type_alias", "CreateWithEqualityFn", 55, 64),
        ("function", "createWithEqualityFnImpl", 66, 80),
        ("function", "useBoundStoreWithEqualityFn", 72, 75),
        ("constant", "createWithEqualityFn", 82, 88),
    ]);
}

// Fork 4fdda779 database, src/middleware/subscribeWithSelector.ts.
#[test]
fn walker_fallback_ts_sample_subscribe_with_selector() {
    sample("src/middleware/subscribeWithSelector.ts", Language::Typescript, &[
        ("import", "../vanilla.ts", 1, 1),
        ("type_alias", "SubscribeWithSelector", 3, 13),
        ("type_alias", "Write", 15, 15),
        ("type_alias", "WithSelectorSubscribe", 17, 19),
        ("interface", "StoreMutators", 23, 25),
        ("property", "['zustand/subscribeWithSelector']", 24, 24),
        ("type_alias", "StoreSubscribeWithSelector", 28, 40),
        ("property", "subscribe", 29, 39),
        ("type_alias", "SubscribeWithSelectorImpl", 42, 44),
        ("function", "subscribeWithSelectorImpl", 47, 71),
        ("constant", "subscribeWithSelector", 72, 73),
    ]);
}

// Fork 4fdda779 database, tests/ssr.test.tsx.
#[test]
fn walker_fallback_ts_sample_ssr() {
    sample("tests/ssr.test.tsx", Language::Tsx, &[
        ("import", "react", 1, 1),
        ("import", "@testing-library/react", 2, 2),
        ("import", "react-dom/server", 3, 3),
        ("import", "vitest", 4, 4),
        ("import", "zustand", 5, 5),
        ("interface", "BearStoreState", 7, 9),
        ("property", "bears", 8, 8),
        ("interface", "BearStoreAction", 11, 13),
        ("property", "increasePopulation", 12, 12),
        ("constant", "initialState", 15, 15),
        ("constant", "useBearStore", 16, 19),
        ("function", "Counter", 21, 32),
        ("function", "Component", 75, 78),
    ]);
}
