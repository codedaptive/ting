//! How the Rust framework walks a Cargo workspace for its crate map (fork `cargo-workspace.ts`), read through the
//! directories it asks the context to list: a literal member (no character of `GLOB_CHARS = /[*?[\]{}!]/`, line 13) is
//! used as written and never walked (`expandMembers`, lines 223–237); a glob member walks from its static prefix, the
//! text before the first glob character cut back to the last `/` (`expandGlobMember`, lines 192–221), and lists nothing
//! outside it. The five-level depth bound is `frameworks_cargo_patterns`' `deep/**` case.
//!
//! The cache: the fork keeps one crate map per context (`cargoWorkspaceMapCache`, a `WeakMap` keyed by the context,
//! rust.ts 24–33). Here the map lives in the `RustMemo` the caller passes, one per context (the same answers, the cache
//! keyed by the memo rather than by the context's identity). So one resolver serves two contexts, each with its own
//! memo, with each context's own crates; and one context asked twice with one memo walks once.

use std::cell::RefCell;
use std::sync::Arc;

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_frameworks::FrameworkRegistry;
use ::resolve_framework_api::FrameworkResolver;
use ::resolve_scope_data::RustMemo;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::ReferenceKind;

use crate::frameworks_support::{reference, workspace};

/// A `MemoryContext` that records every directory it is asked to list, in order.
struct Recorder<'a> {
    inner: &'a MemoryContext,
    listed: RefCell<Vec<String>>,
}

impl<'a> Recorder<'a> {
    fn new(inner: &'a MemoryContext) -> Self {
        Recorder { inner, listed: RefCell::new(Vec::new()) }
    }

    fn listed(&self) -> Vec<String> {
        self.listed.borrow().clone()
    }
}

impl ResolutionContext for Recorder<'_> {
    fn get_nodes_in_file(&self, file_path: &str) -> Vec<Node> {
        self.inner.get_nodes_in_file(file_path)
    }
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.inner.get_nodes_by_name(name)
    }
    fn get_nodes_by_qualified_name(&self, qualified_name: &str) -> Vec<Node> {
        self.inner.get_nodes_by_qualified_name(qualified_name)
    }
    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.inner.get_node_by_id(id)
    }
    fn get_all_files(&self) -> Vec<String> {
        self.inner.get_all_files()
    }
    fn is_indexed_file(&self, path: &str) -> bool {
        self.inner.is_indexed_file(path)
    }
    fn read_file(&self, path: &str) -> Option<String> {
        self.inner.read_file(path)
    }
    fn file_exists(&self, path: &str) -> bool {
        self.inner.file_exists(path)
    }
    fn is_directory(&self, path: &str) -> bool {
        self.inner.is_directory(path)
    }
    fn list_directories(&self, path: &str) -> Vec<String> {
        self.listed.borrow_mut().push(path.to_string());
        self.inner.list_directories(path)
    }
    fn get_supertype_nodes(&self, node_id: &str) -> Vec<Node> {
        self.inner.get_supertype_nodes(node_id)
    }
    fn get_unresolved_supertype_names(&self, node_id: &str) -> Vec<String> {
        self.inner.get_unresolved_supertype_names(node_id)
    }
}

fn rust() -> Arc<dyn FrameworkResolver> {
    FrameworkRegistry::default().get("rust").expect("the rust resolver")
}

/// The file and confidence `rust` answers the crate name `name` with, from `src/main.rs`, over `ctx` with `memo`.
fn answer(rust: &dyn FrameworkResolver, ctx: &dyn ResolutionContext, memo: &RustMemo, name: &str) -> Option<(String, f64)> {
    let r = reference("fn:src/main.rs:main:1", name, ReferenceKind::Edge(EdgeKind::References), Language::Rust, "src/main.rs", 1);
    let found = rust.resolve(&r, ctx, memo)?;
    Some((ctx.get_node_by_id(&found.target_node_id)?.file_path, found.confidence))
}

pub(crate) const CASES: &[crate::Case] = &[
    ("a_literal_member_is_read_as_written_and_no_directory_is_listed", || {
        // cargo-workspace.ts 227–229: a member with no glob character is the candidate itself; `expandGlobMember` never runs.
        let ctx = workspace(r#"members = ["crates/alpha"]"#, &[("crates/alpha", "alpha"), ("crates/beta", "beta")]);
        let rec = Recorder::new(&ctx);
        assert_eq!(
            answer(&*rust(), &rec, &RustMemo::default(), "alpha"),
            Some(("crates/alpha/src/lib.rs".to_string(), 0.95))
        );
        assert_eq!(rec.listed(), Vec::<String>::new());
    }),
    ("a_glob_member_lists_only_its_static_prefix_and_what_is_below_it", || {
        // cargo-workspace.ts 195–199 and 219: `crates/*` has the static prefix `crates`, and the walk starts there, never at
        // the root (`.` in the fork, `""` here) nor in the sibling `other`.
        let ctx = workspace(r#"members = ["crates/*"]"#, &[("crates/alpha", "alpha"), ("other/zeta", "zeta")]);
        let rec = Recorder::new(&ctx);
        assert_eq!(
            answer(&*rust(), &rec, &RustMemo::default(), "alpha"),
            Some(("crates/alpha/src/lib.rs".to_string(), 0.95))
        );
        let listed = rec.listed();
        assert_eq!(listed.first().map(String::as_str), Some("crates"), "{listed:?}");
        assert!(listed.iter().all(|d| d == "crates" || d.starts_with("crates/")), "{listed:?}");
    }),
    ("a_glob_inside_a_segment_cuts_the_static_prefix_back_to_the_last_slash", || {
        // cargo-workspace.ts 195–199: `crates/sub/al*` is cut at `*` to `crates/sub/al`, then back to `crates/sub`.
        let ctx = workspace(
            r#"members = ["crates/sub/al*"]"#,
            &[("crates/sub/alpha", "alpha"), ("crates/other/alto", "alto")],
        );
        let rec = Recorder::new(&ctx);
        assert_eq!(
            answer(&*rust(), &rec, &RustMemo::default(), "alpha"),
            Some(("crates/sub/alpha/src/lib.rs".to_string(), 0.95))
        );
        let listed = rec.listed();
        assert_eq!(listed.first().map(String::as_str), Some("crates/sub"), "{listed:?}");
        assert!(listed.iter().all(|d| d == "crates/sub" || d.starts_with("crates/sub/")), "{listed:?}");
    }),
    ("one_resolver_on_two_contexts_answers_each_from_its_own_workspace", || {
        // rust.ts 24–33: the crate map is per context, so the second context never sees the first one's crates.
        let rust = rust();
        let first = workspace(r#"members = ["crates/*"]"#, &[("crates/alpha", "alpha")]);
        let second = workspace(r#"members = ["libs/*"]"#, &[("libs/alpha", "alpha")]);
        let (first_memo, second_memo) = (RustMemo::default(), RustMemo::default());
        assert_eq!(answer(&*rust, &first, &first_memo, "alpha"), Some(("crates/alpha/src/lib.rs".to_string(), 0.95)));
        assert_eq!(answer(&*rust, &second, &second_memo, "alpha"), Some(("libs/alpha/src/lib.rs".to_string(), 0.95)));
        assert_eq!(answer(&*rust, &first, &first_memo, "alpha"), Some(("crates/alpha/src/lib.rs".to_string(), 0.95)));
    }),
    ("one_context_asked_twice_with_one_memo_answers_the_same_and_walks_once", || {
        // rust.ts 26–28: a cached map is returned as it is, with no second walk.
        let ctx = workspace(r#"members = ["crates/*"]"#, &[("crates/alpha", "alpha"), ("crates/beta", "beta")]);
        let rec = Recorder::new(&ctx);
        let rust = rust();
        let memo = RustMemo::default();
        let first = answer(&*rust, &rec, &memo, "alpha");
        let walked = rec.listed().len();
        assert_eq!(first, Some(("crates/alpha/src/lib.rs".to_string(), 0.95)));
        assert!(walked > 0);
        assert_eq!(answer(&*rust, &rec, &memo, "alpha"), first);
        assert_eq!(answer(&*rust, &rec, &memo, "beta"), Some(("crates/beta/src/lib.rs".to_string(), 0.95)));
        assert_eq!(rec.listed().len(), walked);
    }),
];
