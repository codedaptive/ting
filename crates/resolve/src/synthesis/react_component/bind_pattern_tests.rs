// codechi:test zit
use super::bind_pattern::bind_pattern;
use super::loaded::Loaded;
use super::scopes::Scopes;

// 4fdda779 frameworks/react.ts:1883-1915.

fn module(spec: &str) -> Loaded {
    Loaded::Module { spec: spec.into() }
}

fn export(spec: &str, name: &str) -> Loaded {
    Loaded::Export {
        spec: spec.into(),
        name: name.into(),
    }
}

/// What `pattern` binds `name` to, given `value`: outer `None` when it binds nothing there.
fn bound(pattern: &str, value: Option<Loaded>, name: &str) -> Option<Option<Loaded>> {
    let mut scopes = Scopes::default();
    let root = scopes.open(None);
    bind_pattern(&mut scopes, root, pattern, value);
    scopes.0[root].get(name).cloned()
}

#[test]
fn identifier_takes_the_value() {
    assert_eq!(bound(" Page ", Some(module("./a")), "Page"), Some(Some(module("./a"))));
}

#[test]
fn object_pattern_takes_exports() {
    let pattern = "{ Page, default: Home }";
    assert_eq!(bound(pattern, Some(module("./m")), "Page"), Some(Some(export("./m", "Page"))));
    assert_eq!(bound(pattern, Some(module("./m")), "Home"), Some(Some(export("./m", "default"))));
}

#[test]
fn array_pattern_takes_items_without_their_defaults() {
    let all = Some(Loaded::Array {
        items: vec![Some(module("./a"))],
    });
    assert_eq!(bound("[Page = Fallback]", all.clone(), "Page"), Some(Some(module("./a"))));
    assert_eq!(bound("[Page = Fallback]", all.clone(), "Fallback"), None);
    assert_eq!(bound("[{ Page }]", all, "Page"), Some(Some(export("./a", "Page"))));
}

#[test]
fn rest_element_holds_nothing() {
    assert_eq!(bound("{ a, ...rest }", Some(module("./m")), "rest"), Some(None));
}

#[test]
fn unreadable_pattern_binds_each_word_to_nothing() {
    assert_eq!(bound("{ a, b", Some(module("./m")), "b"), Some(None));
}
