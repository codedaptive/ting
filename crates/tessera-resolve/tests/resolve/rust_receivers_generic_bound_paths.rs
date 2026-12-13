//! Fork rust-generic-bound-paths.test.ts (f2b04c92): a Rust call through a generic type parameter, `Key::get(..)` in
//! `fn map_get<Key: MapKey>`, is to the method the traits its bounds name declare, or the traits they extend
//! (`trait MapKey: Clone + FfiMapKey` makes it `FfiMapKey::get`). A bound from outside the project (`T: Default`) links
//! no project `default`, and two bound traits that both declare the method link neither. The fork's `calls(cg, caller)`
//! is `Graph::call_targets`, the qualified names of the callees, sorted and once each. Every fork case is ported.

use crate::support::e2e::Graph;

const KEYS: &str = r#"pub struct RawMap;

pub trait FfiMapKey: Sized {
    unsafe fn get(map: RawMap, key: Self, value: *mut u8) -> bool;
    unsafe fn insert(map: RawMap, key: Self, value: u8) -> bool;
}

pub trait MapKey: Clone + FfiMapKey {}
"#;

const MAP_GET: &str = r#"use crate::keys::{MapKey, RawMap};

pub struct Map;

impl Map {
    pub fn map_get<Key: MapKey>(key: Key) -> bool {
        unsafe { Key::get(RawMap, key, std::ptr::null_mut()) }
    }
}
"#;

const MAP_INSERT: &str = r#"use crate::keys::{MapKey, RawMap};

pub struct Map;

impl Map {
    pub fn map_insert<Key>(key: Key) -> bool
    where
        Key: MapKey,
    {
        unsafe { Key::insert(RawMap, key, 1) }
    }
}

pub struct Typed<K>(K);

impl<K: MapKey> Typed<K> {
    pub fn lookup(&self) -> bool {
        unsafe { K::get(RawMap, self.0.clone(), std::ptr::null_mut()) }
    }
}
"#;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_key_get_in_fn_map_get_key_map_key_is_ffi_map_key_get_through_the_supertrait", || {
        // fork :66-88: the bound `MapKey` extends `FfiMapKey`, which declares `get`.
        let g = Graph::index(&[
            (
                "Cargo.toml",
                "[package]\nname = \"pb\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            ("src/lib.rs", "pub mod keys;\npub mod map;\n"),
            ("src/keys.rs", KEYS),
            ("src/map.rs", MAP_GET),
        ]);
        assert_eq!(g.call_targets("src/map.rs", "map_get"), ["FfiMapKey::get"]);
    }),
    ("rit_a_bound_in_a_where_clause_and_one_on_the_impl_count_the_same", || {
        // fork :90-124: `where Key: MapKey` on `map_insert` (-> `FfiMapKey::insert`), and `impl<K: MapKey> Typed<K>`
        // on `lookup` (-> `FfiMapKey::get`).
        let g = Graph::index(&[
            (
                "Cargo.toml",
                "[package]\nname = \"pb\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            ("src/lib.rs", "pub mod keys;\npub mod map;\n"),
            ("src/keys.rs", KEYS),
            ("src/map.rs", MAP_INSERT),
        ]);
        assert_eq!(
            g.call_targets("src/map.rs", "map_insert"),
            ["FfiMapKey::insert"]
        );
        assert_eq!(g.call_targets("src/map.rs", "lookup"), ["FfiMapKey::get"]);
    }),
    ("rit_a_bound_from_outside_the_project_links_no_project_default", || {
        // fork :126-148: `T: Default` with `T::default()` links no project `Defaults::default`.
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"pb\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
            (
                "src/lib.rs",
                "pub struct Defaults;\n\nimpl Defaults {\n    pub fn default() -> Defaults {\n        Defaults\n    }\n}\n\npub fn make<T: Default>() -> T {\n    T::default()\n}\n",
            ),
        ]);
        assert_eq!(g.call_targets("src/lib.rs", "make"), Vec::<String>::new());
    }),
    ("rit_two_bound_traits_that_both_declare_the_method_link_neither", || {
        // fork :150-172: `T: Engine + Task`, both declaring `run`, leave `T::run()` unlinked.
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"pb\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
            (
                "src/lib.rs",
                "pub trait Engine {\n    fn run() -> u8;\n}\n\npub trait Task {\n    fn run() -> u8;\n}\n\npub fn start<T: Engine + Task>() -> u8 {\n    T::run()\n}\n",
            ),
        ]);
        assert_eq!(g.call_targets("src/lib.rs", "start"), Vec::<String>::new());
    }),
];
