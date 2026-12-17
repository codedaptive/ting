// codechi:test rit
//! The same-named method whose owner the receiver is named after.

use super::receiver_word_guess::receiver_word_guess;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn method(id: &str, qn: &str, file: &str) -> Node {
    node(id, NodeKind::Method, "run", qn, file, Language::Swift, 1)
}

fn pick(targets: Vec<Node>, receiver: &str, std_name: bool, caller_text: &str) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/U.swift", caller_text);
    let r = uref(
        "caller",
        "x.run",
        EdgeKind::Calls.into(),
        "Sources/U.swift",
        Language::Swift,
        1,
    );
    receiver_word_guess(targets, receiver, std_name, false, &r, &ctx).map(|n| n.id)
}

#[test]
fn zut_the_owner_sharing_most_of_the_receivers_words() {
    let targets = vec![
        method("rule", "PermissionRuleEngine::run", "a.swift"),
        method("job", "JobRunner::run", "b.swift"),
    ];
    assert_eq!(
        pick(targets.clone(), "permissionEngine", false, "").as_deref(),
        Some("rule")
    );
    assert_eq!(pick(targets, "worker", false, ""), None);
}

#[test]
fn zut_a_whole_name_beats_a_shared_last_word() {
    let targets = vec![
        method("redis", "RedisCacheClient::run", "a.swift"),
        method("client", "Client::run", "b.swift"),
    ];
    assert_eq!(
        pick(targets, "client", false, "").as_deref(),
        Some("client")
    );
}

#[test]
fn zut_a_std_name_needs_the_owner_named_and_a_double_needs_naming() {
    let targets = vec![
        method("heap", "TopKHeap::run", "a.swift"),
        method("bag", "Bag::run", "b.swift"),
    ];
    assert_eq!(pick(targets.clone(), "items", true, ""), None);
    let doubles = vec![
        method("mock", "MockedRunner::run", "a.swift"),
        method("x", "Other::run", "b.swift"),
    ];
    assert_eq!(pick(doubles.clone(), "runner", false, ""), None);
    assert_eq!(
        pick(doubles, "runner", false, "MockedRunner()").as_deref(),
        Some("mock")
    );
}

#[test]
fn zut_never_the_caller_itself() {
    let targets = vec![
        method("caller", "JobRunner::run", "a.swift"),
        method("y", "Other::run", "b.swift"),
    ];
    assert_eq!(pick(targets, "jobRunner", false, ""), None);
}

fn py_method(id: &str, qn: &str) -> Node {
    node(id, NodeKind::Method, "flush_all", qn, "store.py", Language::Python, 1)
}

fn chain_pick(targets: Vec<Node>, receiver: &str) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("app.py", "");
    let r = uref(
        "caller",
        &format!("{receiver}.flush_all"),
        EdgeKind::Calls.into(),
        "app.py",
        Language::Python,
        1,
    );
    receiver_word_guess(targets, receiver, false, true, &r, &ctx).map(|n| n.id)
}

#[test]
fn zut_a_python_chain_scores_its_last_segment_through_the_head_noun() {
    // name-matcher.ts:25462,25485-25486: `self.session` names a SessionStore, not a CacheStore.
    let targets = vec![
        py_method("cache", "CacheStore::flush_all"),
        py_method("session", "SessionStore::flush_all"),
    ];
    assert_eq!(chain_pick(targets, "self.session").as_deref(), Some("session"));
}

#[test]
fn zut_a_python_chain_head_matches_with_a_trailing_s_dropped_or_the_whole_link() {
    let lists = vec![py_method("list", "ShoppingList::flush_all")];
    assert_eq!(chain_pick(lists, "db.shopping_lists").as_deref(), Some("list"));
    let whole = vec![py_method("nl", "NodeList::flush_all")];
    assert_eq!(chain_pick(whole, "self.nodelist").as_deref(), Some("nl"));
}

#[test]
fn zut_a_python_chain_owner_sharing_only_another_word_is_no_guess() {
    // name-matcher.ts:25481-25486: mealie's `database.group_shopping_lists` is no GroupRepositoryAIProvider.
    let targets = vec![py_method("g", "GroupRepositoryAIProvider::flush_all")];
    assert_eq!(chain_pick(targets, "database.group_shopping_lists"), None);
    let leaf = vec![py_method("leaf", "Leaf::flush_all")];
    assert_eq!(chain_pick(leaf, "self.a.b"), None);
}

fn owner(id: &str, qn: &str, file: &str, language: Language) -> Node {
    node(id, NodeKind::Method, "Run", qn, file, language, 1)
}

/// Fork name-matcher.ts:25500-25517: two `Color`s score alike against `color` (5 each). VB.NET breaks the tie with
/// `breakVbTie` (the nearer directory here, no project root) and makes no guess when it decides none; another
/// language keeps the first. Each row: language, the tied owners' files, the pick.
#[test]
fn zut_a_vbnet_tie_is_broken_or_left_unguessed() {
    for (language, files, want) in [
        (Language::Vbnet, ["Tool/Color.vb", "App/Color.vb"], Some("second")),
        (Language::Vbnet, ["Tool/Color.vb", "Lib/Color.vb"], None),
        (Language::Swift, ["Tool/Color.vb", "App/Color.vb"], Some("first")),
    ] {
        let targets = vec![
            owner("first", "Tool::Color::Run", files[0], language),
            owner("second", "App::Color::Run", files[1], language),
        ];
        let ctx = MemoryContext::default();
        let r = uref("caller", "color.Run", EdgeKind::Calls.into(), "App/Main/Form.vb", language, 1);
        let got = receiver_word_guess(targets, "color", false, false, &r, &ctx).map(|n| n.id);
        assert_eq!(got.as_deref(), want, "{language:?} {files:?}");
    }
}
