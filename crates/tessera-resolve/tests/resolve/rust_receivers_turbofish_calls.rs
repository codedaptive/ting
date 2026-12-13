//! Fork rust-turbofish-calls.test.ts (f2b04c92): a Rust call written with a turbofish, `s.get::<u32>()`, `helper::<u8>()`,
//! `Pool::<u8>::new()`, calls the function the turbofish wraps, and keeps no type arguments in the call's name.
//!
//! Case map (fork `it` number, line of the fork's file):
//! 1 typed-local method reaches its type's method (95-98): ported.
//! 2 free function and path call reach what they name (100-106): ported.
//! 3 call on self or a field of self (108-110): ported.
//! 4 chain through a turbofish path reaches what it returns (112-115, `Pool::<u8>::new().len()` at line 70):
//!   ported further down (`rit_u3_a_chain_through_a_turbofish_path_keeps_each_len_edge`): the chain is the fork's
//!   matchScopedCallChain (name-matcher.ts:29786-29792), which the shared Rust routing enables for Rust.
//! 5 keeps no type arguments in a call reference (117-124): ported in part. The `refName` metadata is the extractor's
//!   and the resolver copies it onto the edge; the resolver-side assertion (the `calls` edges exist) and the
//!   no-`::<` check on the edge metadata are both asserted here.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;

const FILES: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n",
    ),
    (
        "src/main.rs",
        r#"pub struct Store {
    cache: Cache,
}

impl Store {
    pub fn get<T>(&self) -> Option<T> { None }

    pub fn own(&self) {
        let _ = self.get::<u16>();
        let _ = self.cache.load::<u8>();
    }
}

pub struct Cache;

impl Cache {
    pub fn load<T>(&self) -> Option<T> { None }
}

/// A distractor: another `get` the typed receiver must win over.
pub struct Other;

impl Other {
    pub fn get<T>(&self) -> Option<T> { None }
}

pub struct Pool<T> {
    items: Vec<T>,
}

impl<T> Pool<T> {
    pub fn new() -> Pool<T> { Pool { items: Vec::new() } }
    pub fn create<U>() -> Pool<T> { Pool { items: Vec::new() } }
    pub fn len(&self) -> usize { self.items.len() }
}

pub fn helper<T>() -> u8 { 0 }

pub fn run<F>(f: F) -> u8 { 0 }

pub fn calls(s: &Store) {
    let _ = s.get::<u32>();
    let _ = helper::<Vec<u8>>();
    let _ = Pool::<u8>::new();
    let _ = Pool::<u8>::create::<u16>();
    let _ = run::<fn() -> u8>(helper::<u8>);
}

pub fn chains() -> usize {
    Pool::<u8>::new().len() + Pool::<u8>::create::<u16>().len()
}

fn main() {}
"#,
    ),
];

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_method_call_on_a_typed_local_reaches_its_types_method", || {
        // fork :95-98: `s.get::<u32>()` on `s: &Store` is `Store::get`, not the `Other::get` distractor.
        let g = Graph::index(FILES);
        let targets = g.call_targets("src/main.rs", "calls");
        assert!(targets.contains(&"Store::get".to_string()), "{targets:?}");
        assert!(!targets.contains(&"Other::get".to_string()), "{targets:?}");
    }),
    ("rit_a_free_function_and_a_path_call_reach_what_they_name_type_arguments_and_all", || {
        // fork :100-106: `helper::<Vec<u8>>()`, `run::<fn() -> u8>(helper::<u8>)`, `Pool::<u8>::new()`, `Pool::<u8>::create::<u16>()`.
        let g = Graph::index(FILES);
        let targets = g.call_targets("src/main.rs", "calls");
        for name in ["helper", "run", "Pool::new", "Pool::create"] {
            assert!(targets.contains(&name.to_string()), "{name} in {targets:?}");
        }
    }),
    // fork :108-110: `self.get::<u16>()` is `Store::get`; `self.cache.load::<u8>()` is `Cache::load`.
    graph_case!("rit_a_call_on_self_or_on_a_field_of_self_reaches_the_method", FILES;
        call_targets("src/main.rs", "own") => ["Cache::load", "Store::get"],
    ),
    ("rit_keeps_no_type_arguments_in_a_call_reference", || {
        // fork :117-124 (case 5, in part): the `calls` edges out of `calls` exist, and none of their `refName` metadata
        // keeps a `::<` type argument. Extraction writes `refName`; the resolver keeps it on the edge it creates.
        let g = Graph::index(FILES);
        let edges = g.out_of(
            |n| n.file_path == "src/main.rs" && n.name == "calls",
            &[EdgeKind::Calls],
        );
        assert!(!edges.is_empty());
        let with_args: Vec<String> = edges
            .iter()
            .filter_map(|(e, _)| e.metadata.as_ref()?.get("refName")?.as_str())
            .filter(|name| name.contains("::<"))
            .map(str::to_string)
            .collect();
        assert_eq!(with_args, Vec::<String>::new());
    }),
    ("rit_u3_a_chain_through_a_turbofish_path_keeps_each_len_edge", || {
        // fork :112-115: `Pool::<u8>::new().len() + Pool::<u8>::create::<u16>().len()` makes two `.len()` edges, and both
        // are kept (a call per edge, not one per target).
        let g = Graph::index(FILES);
        let mut targets: Vec<String> = g
            .out_of(
                |n| n.file_path == "src/main.rs" && n.name == "chains",
                &[EdgeKind::Calls],
            )
            .into_iter()
            .map(|(_, target)| target.qualified_name.clone())
            .collect();
        targets.sort();
        assert_eq!(
            targets,
            ["Pool::create", "Pool::len", "Pool::len", "Pool::new"]
        );
    }),
];
