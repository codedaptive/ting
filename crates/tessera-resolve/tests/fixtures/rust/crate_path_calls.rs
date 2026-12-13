const FILES: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        r#"[workspace]
resolver = "2"
members = [
    "packages/kits/PersistenceKit/rust",
    "packages/kits/ModelRuntimeKit/rust",
    "packages/kits/LocusKit/rust",
    "packages/kits/OtherKit/rust",
    "packages/kits/InlineKit/rust",
    "packages/kits/FnLocalKit/rust",
    "packages/kits/UseAliasKit/rust",
    "packages/kits/StdNamesakeKit/rust",
    "packages/kits/OrderKit/rust",
    "packages/kits/RefImplKit/rust",
    "packages/kits/ExternA/rust",
    "packages/kits/ExternRootKit/rust",
]
"#,
    ),
    (
        "packages/kits/PersistenceKit/rust/Cargo.toml",
        "[package]\nname = \"persistence-kit\"\nversion = \"0.1.0\"\n\n[lib]\nname = \"persistence_kit\"\npath = \"src/lib.rs\"\n",
    ),
    (
        "packages/kits/PersistenceKit/rust/src/lib.rs",
        "mod in_list;\npub mod store;\npub use in_list::{query_in_chunks, delete_in_chunks};\n",
    ),
    (
        "packages/kits/PersistenceKit/rust/src/in_list.rs",
        "pub fn query_in_chunks(n: usize) -> usize {\n    n\n}\n\npub fn delete_in_chunks(n: usize) -> usize {\n    n\n}\n",
    ),
    (
        "packages/kits/PersistenceKit/rust/src/store.rs",
        "pub fn open_store() -> usize {\n    0\n}\n",
    ),
    (
        "packages/kits/ModelRuntimeKit/rust/Cargo.toml",
        "[package]\nname = \"model-runtime-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/ModelRuntimeKit/rust/src/lib.rs",
        "pub mod process_policy;\nmod installed_package;\npub use installed_package::*;\npub mod worker_command;\n",
    ),
    (
        "packages/kits/ModelRuntimeKit/rust/src/process_policy.rs",
        "pub fn is_coreml_contention(s: &str) -> bool {\n    s.is_empty()\n}\n",
    ),
    (
        "packages/kits/ModelRuntimeKit/rust/src/installed_package.rs",
        "pub struct InstalledModelPackage {\n    pub id: usize,\n}\n\nimpl InstalledModelPackage {\n    pub fn read(id: usize) -> InstalledModelPackage {\n        InstalledModelPackage { id }\n    }\n}\n",
    ),
    (
        "packages/kits/ModelRuntimeKit/rust/src/worker_command.rs",
        "pub fn run_from_args() {}\n",
    ),
    (
        "packages/kits/LocusKit/rust/Cargo.toml",
        "[package]\nname = \"locus-kit\"\nversion = \"0.1.0\"\n\n[dependencies]\npersistence-kit = { path = \"../../PersistenceKit/rust\" }\nmodel-runtime-kit = { path = \"../../ModelRuntimeKit/rust\" }\n\n[dev-dependencies]\npersistence-kit = { path = \"../../PersistenceKit/rust\", features = [\"test-support\"] }\n",
    ),
    (
        "packages/kits/LocusKit/rust/src/lib.rs",
        "pub mod fact_enumeration;\nmod fact_canonical_deletion;\npub mod callers;\npub mod uses_std;\npub mod m;\npub mod shapes;\n",
    ),
    (
        "packages/kits/LocusKit/rust/src/fact_enumeration.rs",
        "pub struct FactCanonicalValueStore;\n\npub fn enumerate() -> usize {\n    0\n}\n",
    ),
    // The impl lives in a different file than the struct.
    (
        "packages/kits/LocusKit/rust/src/fact_canonical_deletion.rs",
        "impl crate::fact_enumeration::FactCanonicalValueStore {\n    pub(crate) fn delete_for_source(n: usize) -> usize {\n        n\n    }\n}\n",
    ),
    // A trait, and a struct of the same name in another module with an inherent method of the trait's method's name.
    (
        "packages/kits/LocusKit/rust/src/m.rs",
        "pub trait SomeTrait {\n    fn get() -> usize;\n}\n",
    ),
    (
        "packages/kits/LocusKit/rust/src/shapes.rs",
        "pub struct SomeTrait;\n\nimpl SomeTrait {\n    pub fn get() -> usize {\n        0\n    }\n}\n",
    ),
    (
        "packages/kits/LocusKit/rust/src/callers.rs",
        r#"pub fn via_reexport_query() -> usize {
    persistence_kit::query_in_chunks(1)
}

pub fn via_reexport_delete() -> usize {
    persistence_kit::delete_in_chunks(1)
}

pub fn via_crate_module() -> usize {
    persistence_kit::store::open_store()
}

pub fn via_crate_module_policy() -> bool {
    model_runtime_kit::process_policy::is_coreml_contention("x")
}

pub fn via_crate_type_method() -> usize {
    model_runtime_kit::InstalledModelPackage::read(1).id
}

pub fn via_crate_impl_elsewhere() -> usize {
    crate::fact_enumeration::FactCanonicalValueStore::delete_for_source(2)
}

pub fn control_crate_fn() -> usize {
    crate::fact_enumeration::enumerate()
}

pub fn via_trait_path() -> usize {
    crate::m::SomeTrait::get()
}

pub fn via_missing_module() -> usize {
    crate::nowhere::InstalledModelPackage::read(1).id
}

pub fn via_std_traits() -> String {
    let _n: usize = Default::default();
    String::from("x")
}
"#,
    ),
    (
        "packages/kits/LocusKit/rust/src/uses_std.rs",
        "use std::fs;\n\npub fn loads() {\n    let _ = fs::read(\"x\");\n}\n",
    ),
    (
        "packages/kits/LocusKit/rust/src/bin/worker.rs",
        "fn main() {\n    model_runtime_kit::worker_command::run_from_args();\n}\n",
    ),
    // A workspace crate LocusKit does not depend on, with namesakes.
    (
        "packages/kits/OtherKit/rust/Cargo.toml",
        "[package]\nname = \"other-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/OtherKit/rust/src/lib.rs",
        r#"pub mod store;

pub fn query_in_chunks(n: usize) -> usize {
    n
}

pub fn delete_in_chunks(n: usize) -> usize {
    n
}

pub struct InstalledModelPackage {
    pub id: usize,
}

impl InstalledModelPackage {
    pub fn read(id: usize) -> InstalledModelPackage {
        InstalledModelPackage { id }
    }
}
"#,
    ),
    (
        "packages/kits/OtherKit/rust/src/store.rs",
        "pub fn open_store() -> usize {\n    1\n}\n",
    ),
    // Two inline modules in one file, each with a `Cache`: a's has only a trait's provided `open`, b's an inherent `open`.
    (
        "packages/kits/InlineKit/rust/Cargo.toml",
        "[package]\nname = \"inline-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/InlineKit/rust/src/lib.rs",
        r#"pub mod a {
    pub struct Cache;
    pub trait Open {
        fn open() -> usize {
            1
        }
    }
    impl Open for Cache {}
}

pub mod b {
    pub struct Cache;
    impl Cache {
        pub fn open() -> usize {
            2
        }
    }
}

use a::Open;

pub fn caller() -> usize {
    crate::a::Cache::open()
}

pub fn control_b() -> usize {
    crate::b::Cache::open()
}
"#,
    ),
    // The crate root's `Cache` has only a trait's provided `open`; a function declares a `Cache` of its own, whose inherent
    // `open` is no root `Cache`'s.
    (
        "packages/kits/FnLocalKit/rust/Cargo.toml",
        "[package]\nname = \"fn-local-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/FnLocalKit/rust/src/lib.rs",
        r#"pub struct Cache;
pub trait Open {
    fn open() -> usize {
        1
    }
}
impl Open for Cache {}

pub fn build_local() {
    struct Cache;
    impl Cache {
        pub fn open() -> usize {
            2
        }
    }
    let _ = Cache::open();
}

pub fn caller() -> usize {
    crate::Cache::open()
}
"#,
    ),
    // Two modules with a `Cache` each; a `use` in caller's body makes `a` name crate::b there, as a `mod a` in caller_mod's
    // body makes `a` that module there, so neither's `a::Cache::open()` is module a's.
    (
        "packages/kits/UseAliasKit/rust/Cargo.toml",
        "[package]\nname = \"use-alias-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/UseAliasKit/rust/src/lib.rs",
        r#"pub mod a {
    pub struct Cache;
    impl Cache {
        pub fn open() -> usize {
            1
        }
    }
}

pub mod b {
    pub struct Cache;
    impl Cache {
        pub fn open() -> usize {
            2
        }
    }
}

pub fn caller() -> usize {
    use crate::b as a;
    a::Cache::open()
}

pub fn control_a() -> usize {
    a::Cache::open()
}

pub fn caller_mod() -> usize {
    mod a {
        pub use crate::b::Cache;
    }
    a::Cache::open()
}
"#,
    ),
    // A crate whose own `core::cell` module declares a `RefCell::new`: in user.rs, which declares no `core`,
    // `core::cell::RefCell` is std's.
    (
        "packages/kits/StdNamesakeKit/rust/Cargo.toml",
        "[package]\nname = \"std-namesake-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/StdNamesakeKit/rust/src/lib.rs",
        "pub mod core;\npub mod user;\n",
    ),
    (
        "packages/kits/StdNamesakeKit/rust/src/user.rs",
        "pub fn caller() {\n    let _a = core::cell::RefCell::new(1);\n    let _b = std::cell::RefCell::new(2);\n}\n\npub fn control() -> usize {\n    crate::core::cell::RefCell::new(3).0\n}\n",
    ),
    ("packages/kits/StdNamesakeKit/rust/src/core/mod.rs", "pub mod cell;\n"),
    (
        "packages/kits/StdNamesakeKit/rust/src/core/cell.rs",
        "pub struct RefCell(pub usize);\n\nimpl RefCell {\n    pub fn new(n: usize) -> RefCell {\n        RefCell(n)\n    }\n}\n",
    ),
    // A function declared before the crate's own `pub mod a` declares a `mod a` of its own; at module level `a` is still
    // the crate's module a. (Fork fixture lines 381-384.)
    (
        "packages/kits/OrderKit/rust/Cargo.toml",
        "[package]\nname = \"order-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/OrderKit/rust/src/lib.rs",
        r#"pub fn decoy() {
    mod a {
        pub use crate::b::Cache;
    }
}

pub mod a {
    pub struct Cache;
    impl Cache {
        pub fn open() -> usize {
            1
        }
    }
}

pub mod b {
    pub struct Cache;
    impl Cache {
        pub fn open() -> usize {
            2
        }
    }
}

pub fn via_order() -> usize {
    a::Cache::open()
}
"#,
    ),
    // `Cache` takes the trait's provided `open`; the `impl` for `&Cache` writes its own, which is the reference type's,
    // never `Cache`'s.
    (
        "packages/kits/RefImplKit/rust/Cargo.toml",
        "[package]\nname = \"ref-impl-kit\"\nversion = \"0.1.0\"\n",
    ),
    (
        "packages/kits/RefImplKit/rust/src/lib.rs",
        r#"pub struct Cache;

pub trait Open {
    fn open() -> usize {
        1
    }
}

impl Open for Cache {}

impl Open for &crate::Cache {
    fn open() -> usize {
        3
    }
}

pub fn caller() -> usize {
    crate::Cache::open()
}
"#,
    ),
    // The external crate `a`, and a crate that depends on it and declares a `mod a` of its own: `::a::Cache::open()` names
    // the external crate's (edition 2021).
    (
        "packages/kits/ExternA/rust/Cargo.toml",
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    ),
    (
        "packages/kits/ExternA/rust/src/lib.rs",
        "pub struct Cache;\n\nimpl Cache {\n    pub fn open() -> usize {\n        2\n    }\n}\n",
    ),
    (
        "packages/kits/ExternRootKit/rust/Cargo.toml",
        "[package]\nname = \"extern-root-kit\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\na = { path = \"../../ExternA/rust\" }\n",
    ),
    (
        "packages/kits/ExternRootKit/rust/src/lib.rs",
        r#"pub mod a {
    pub struct Cache;
    impl Cache {
        pub fn open() -> usize {
            1
        }
    }
}

pub fn caller() -> usize {
    ::a::Cache::open()
}
"#,
    ),
];
