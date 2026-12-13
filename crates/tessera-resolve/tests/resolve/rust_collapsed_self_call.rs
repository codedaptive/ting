//! Collapsed Rust calls must not turn another receiver's method into recursion.

use crate::support::e2e::Graph;

const MANIFEST: &str = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n";

// CorpusKit bundle_store.rs:21-22,43,49-66.
const PARENT_CHAIN_CACHE: &str = r#"use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Default)]
struct ParentChainCache {
    cache: Mutex<HashMap<Uuid, (Uuid, Uuid)>>,
}

impl ParentChainCache {
    fn set(&self, key: Uuid, parent: Uuid, grandparent: Uuid) {
        self.cache.lock().unwrap().insert(key, (parent, grandparent));
    }

    fn get(&self, key: Uuid) -> Option<(Uuid, Uuid)> {
        self.cache.lock().unwrap().get(&key).copied()
    }

    fn clear(&self) {
        self.cache.lock().unwrap().clear();
    }
}
"#;

const NODE_CALLS: &str = r#"struct Node { x: u8 }
impl Node {
    fn len(&self) -> usize {
        Node { x: 1 }.len()
    }
    fn size(&self) -> usize {
        self.len()
    }
}
"#;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_mutex_hash_map_clear_is_not_recursive", || {
        // Fork name-matcher.ts:32275, :4423-4427, :4325-4351, :32831-32834.
        let g = Graph::index(&[("Cargo.toml", MANIFEST), ("src/lib.rs", PARENT_CHAIN_CACHE)]);
        assert_eq!(g.named("clear"), ["method ParentChainCache::clear"]);
        assert_eq!(g.call_targets("src/lib.rs", "clear"), Vec::<String>::new());
    }),
    ("rit_mutex_hash_map_get_is_not_recursive", || {
        // Fork name-matcher.ts:32275, :4423-4427, :4325-4351, :32831-32834.
        let g = Graph::index(&[("Cargo.toml", MANIFEST), ("src/lib.rs", PARENT_CHAIN_CACHE)]);
        assert_eq!(g.named("get"), ["method ParentChainCache::get"]);
        assert_eq!(g.call_targets("src/lib.rs", "get"), Vec::<String>::new());
    }),
    ("rit_resident_host_manager_start_is_not_recursive", || {
        // Fork name-matcher.ts:32275, :4423-4427, :4325-4351, :32831-32834.
        // resident_host.rs:24,27,160-166,248-258: the manager lives in another module.
        let g = Graph::index(&[
            ("Cargo.toml", MANIFEST),
            ("src/manager.rs", "pub struct MootManager;\npub struct ManagerError;\n"),
            ("src/lib.rs", r#"mod manager;
use std::sync::{Arc, Mutex};
use crate::manager::{ManagerError, MootManager};

pub struct ResidentHost {
    manager: Arc<Mutex<MootManager>>,
}

impl ResidentHost {
    pub fn start(&mut self) -> Result<(), ManagerError> {
        self.manager.lock().unwrap().start()?;
        Ok(())
    }
}
"#),
        ]);
        assert_eq!(g.named("start"), ["method ResidentHost::start"]);
        assert_eq!(g.call_targets("src/lib.rs", "start"), Vec::<String>::new());
    }),
    ("rit_self_method_recursion_keeps_its_target", || {
        // Fork name-matcher.ts:32275, :4423-4427, :4325-4351, :32831-32834.
        let g = Graph::index(&[
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", r#"struct Walker;
impl Walker {
    fn walk(&self, n: u32) { if n > 0 { self.walk(n - 1) } }
}
"#),
        ]);
        assert_eq!(g.call_targets("src/lib.rs", "walk"), ["Walker::walk"]);
    }),
    // Fork name-matcher.ts:32831-32834 types the written receiver; :32275 and :4423-4427 refuse the self-target.
    ("rit_typed_literal_receiver_does_not_target_the_caller", || {
        let g = Graph::index(&[("Cargo.toml", MANIFEST), ("src/lib.rs", NODE_CALLS)]);
        assert_eq!(g.named("len"), ["method Node::len"]);
        assert_eq!(g.call_targets("src/lib.rs", "len"), Vec::<String>::new());
    }),
    // Fork name-matcher.ts:32275 and :4423-4427 retain an ordinary self call to another method.
    ("rit_self_call_from_another_method_keeps_its_target", || {
        let g = Graph::index(&[("Cargo.toml", MANIFEST), ("src/lib.rs", NODE_CALLS)]);
        assert_eq!(g.call_targets("src/lib.rs", "size"), ["Node::len"]);
    }),
    ("rit_free_function_recursion_keeps_its_target", || {
        // Fork name-matcher.ts:32275, :4423-4427, :4325-4351, :32831-32834.
        let g = Graph::index(&[
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", r#"fn fact(n: u64) -> u64 {
    if n == 0 { 1 } else { n * fact(n - 1) }
}
"#),
        ]);
        assert_eq!(g.call_targets("src/lib.rs", "fact"), ["fact"]);
    }),
];
