#[path = "answers/fixture.rs"]
mod fixture;
use fixture::answer;
use fixture::{fixture, rows};
use serde_json::json;

#[test]
fn deep() {
    let (g, mut u) = fixture(&[("a", "b"), ("b", "c"), ("c", "d"), ("d", "e")]);
    let r = rows(&g, &u);
    assert_eq!(r[0]["evidence"]["chain"], json!(["a", "b", "c", "d", "e"]));
    assert_eq!(r[0]["weight"], 4);
    u.tests.insert("d/f.py".into());
    assert_eq!(rows(&g, &u), json!([]));
}
#[test]
fn around() {
    let (g, mut u) = fixture(&[("a", "b"), ("b", "c"), ("a", "c")]);
    assert_eq!(rows(&g, &u), json!([]));
    u.public.insert("b".into());
    assert!(!rows(&g, &u).as_array().unwrap().iter().any(|r| r["kind"] == "around"));
    u.forwards.insert("b".into(), 3);
    let r = rows(&g, &u);
    assert_eq!(r[0]["kind"], "around");
    assert_eq!(r[0]["evidence"]["wrappers"][0]["item"], "b/f.py::b");
    assert_eq!(r[0]["evidence"]["uses"][0]["file"], "a/f.py");
    assert_eq!(r[0]["evidence"]["uses"][0]["line"], 3);
}
#[test]
fn duplicate() {
    let (g, mut u) = fixture(&[("a", "b"), ("b", "c")]);
    for id in ["a", "b", "c"] {
        u.bodies.insert(id.into(), ("abcd".into(), 24));
    }
    assert_eq!(rows(&g, &u), json!([]));
    for b in u.bodies.values_mut() {
        b.1 = 25;
    }
    let r = rows(&g, &u);
    assert_eq!(r.as_array().unwrap().len(), 1);
    assert_eq!(r[0]["evidence"]["places"].as_array().unwrap().len(), 3);
    assert_eq!(answer(&g, &u, &["c".into()], true)["total"], 1);
    u.tests.insert("a/f.py".into());
    assert_eq!(rows(&g, &u)[0]["evidence"]["class"], "test/library");
    u.tests.extend(["b/f.py".into(), "c/f.py".into()]);
    assert_eq!(rows(&g, &u)[0]["evidence"]["class"], "test-setup");
    u.bodies.get_mut("b").unwrap().0 = "other".into();
    u.bodies.remove("c");
    assert_eq!(rows(&g, &u), json!([]));
}
#[test]
fn misplaced() {
    let (g, mut u) = fixture(&[("a", "b")]);
    u.public.insert("b".into());
    let r = rows(&g, &u);
    assert_eq!(r[0]["kind"], "misplaced");
    assert_eq!(r[0]["evidence"]["destination"], "a");
    assert_eq!(r[0]["evidence"]["callers"][0]["line"], 3);
}
#[test]
fn lower_dependency() {
    let (g, mut u) = fixture(&[("a", "b"), ("c", "b"), ("b", "d"), ("a", "d"), ("c", "d")]);
    u.public.insert("b".into());
    assert!(rows(&g, &u)
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["evidence"]["destination"] == "d"));
}
#[test]
fn hub() {
    let (g, mut u) = fixture(&[("a", "b"), ("c", "b")]);
    assert_eq!(rows(&g, &u), json!([]));
    u.effects
        .entry("b".into())
        .or_default()
        .insert(("b/f.py".into(), 3, "open".into()));
    let r = rows(&g, &u);
    assert_eq!(r[0]["kind"], "hub");
    assert_eq!(r[0]["evidence"]["dependents"], json!(["a", "c"]));
    assert_eq!(r[0]["weight"], 2);
}
#[test]
fn page_and_ties() {
    let (g, mut u) = fixture(&[]);
    for i in 0..51 {
        let key = format!("u{i:02}");
        u.dependencies.entry("a".into()).or_default().insert(key.clone());
        u.effects
            .entry(key)
            .or_default()
            .insert(("f.py".into(), 1, "open".into()));
    }
    let page = answer(&g, &u, &[], false);
    assert_eq!(page["shown"], 50);
    assert_eq!(page["total"], 51);
    assert_eq!(page["candidates"][49]["unit"], "u49");
    assert_eq!(page["completeness"]["reasons"][0]["kind"], "cut-short");
    assert_eq!(page.to_string(), answer(&g, &u, &[], false).to_string());
    u.effects.remove("u50");
    assert_eq!(answer(&g, &u, &[], false)["completeness"]["complete"], true);
}
#[test]
fn unsupported() {
    let (g, mut u) = fixture(&[]);
    assert_eq!(rows(&g, &u), json!([]));
    u.unsupported.insert("web".into(), "go".into());
    assert_eq!(
        answer(&g, &u, &[], true),
        json!({"unsupported":"not supported for go yet"})
    );
}

#[test]
fn collapsed_cycle() {
    let (g, u) = fixture(&[("a", "b"), ("b", "c"), ("c", "a"), ("c", "d"), ("d", "e")]);
    let r = rows(&g, &u);
    assert_eq!(r.as_array().unwrap().len(), 1);
    assert_eq!(r[0]["weight"], 6);
    assert_eq!(r[0]["evidence"]["cycle"], json!(["a", "b", "c"]));
    assert_eq!(r[0]["evidence"]["closing"]["site"]["file"], "c/f.py");
    assert_eq!(answer(&g, &u, &["b".into()], true)["total"], 1);
}

#[test]
fn lower_must_be_reachable_without_the_owner() {
    let (g, mut u) = fixture(&[("a", "b"), ("c", "b"), ("b", "d")]);
    u.public.insert("b".into());
    assert_eq!(rows(&g, &u), json!([]));
}

#[test]
fn reexport_is_not_a_bypass() {
    let (g, mut u) = fixture(&[("a", "b"), ("b", "c"), ("a", "c")]);
    u.rust_imports.insert("a".into(), ["b".to_string()].into());
    assert_eq!(rows(&g, &u), json!([]));
}
