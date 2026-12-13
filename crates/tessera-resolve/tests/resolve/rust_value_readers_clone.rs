//! Fork name-matcher.ts:12517-12521 (4fdda779): only a bare local keeps its type through `clone()`;
//! a field clone falls through to method lookup, and the unread local goes to the capitalized-receiver
//! strategy (`decoy` names `Decoy`, fork :25242-25285, confidence 0.8).

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;

const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n"),
    ("src/item.rs", "pub struct Item;\nimpl Item { pub fn method(&self) {} }\n"),
    ("src/main.rs", r#"mod item;
struct Holder { inner: item::Item }
struct Decoy;
impl Decoy { fn method(&self) {} }
impl Holder {
    fn run(&self) {
        let decoy = self.inner.clone();
        decoy.method();
    }
}
"#),
];

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_field_clone_leaves_the_local_to_the_capitalized_receiver", || {
        let g = Graph::index(FILES);
        let calls = g.out_of(|n| n.file_path == "src/main.rs" && n.name == "run", &[EdgeKind::Calls]);
        let methods: Vec<_> = calls.iter().filter(|(_, target)| target.name == "method").collect();
        assert_eq!(methods.len(), 1, "{calls:?}");
        let (edge, target) = methods[0];
        assert_eq!((target.file_path.as_str(), target.start_line), ("src/main.rs", 4));
        let meta = edge.metadata.as_ref().unwrap();
        assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("instance-method"));
        assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.8));
    }),
];
