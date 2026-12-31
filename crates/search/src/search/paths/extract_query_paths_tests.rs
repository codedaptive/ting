// codechi:test rit
//! `extract_query_paths`: the fork's `__tests__/query-paths.test.ts` (resolution and stripping, kebab basenames,
//! dotless spans decided on disk, line anchors, same-named files narrowed by named symbols).

use std::cell::RefCell;
use std::collections::HashMap;

use crate::search::paths::extract_query_paths;
use crate::search::paths::QueryLineAnchor;
use crate::search::paths::QueryPathExtraction;
use crate::search::paths::QueryPathOptions;
use crate::search::paths::QuerySetAsideMatch;

const INDEX: &[&str] = &[
    "src/routes/m/projects/[id]/runs/[runId]/+page.svelte",
    "src/routes/m/projects/[id]/chat/[scope]/+page.svelte",
    "src/routes/m/projects/[id]/+page.svelte",
    "src/routes/(protected)/chat-window/+page.svelte",
    "src/lib/chat-manager.ts",
    "src/lib/task-runner-manager.ts",
    "src/lib/stores/sqlite-store.ts",
    "src/lib/stores/postgresql-store.ts",
    "src/components/training-set-page/training-set-page.tsx",
    "src/components/training-set-page/training-set-page-background-images.tsx",
    "src/components/training-set-page/training-set-page.module.scss",
    "src/components/training-set-page/background-image-table.tsx",
    "src/components/modal/add-to-training-set/add-to-training-set.tsx",
    "src/pages/library-page-layout.tsx",
    "src/api/job-manager/backgrounds.ts",
    "src/x/generic-modal.tsx",
    "src/y/generic-modal.tsx",
    "scripts/pre-commit",
    "src/a/user-profile.tsx",
    "src/b/user-profile.tsx",
    "src/c/user-profile.tsx",
    "src/d/user-profile.tsx",
];
const CHAT: &str = "src/lib/chat-manager.ts";
const REGISTRY: &str = "src/editor/config/editorOptions.ts";
const HELPER: &str = "src/workbench/editor/editorOptions.ts";

fn index() -> Vec<String> {
    INDEX.iter().map(|p| p.to_string()).collect()
}

fn shared() -> Vec<String> {
    let mut paths = index();
    paths.push(REGISTRY.to_string());
    paths.push(HELPER.to_string());
    paths
}

fn run(q: &str) -> QueryPathExtraction {
    extract_query_paths(q, &index(), &QueryPathOptions::default())
}

fn passthrough(q: &str) -> QueryPathExtraction {
    QueryPathExtraction {
        stripped_query: q.to_string(),
        ..QueryPathExtraction::default()
    }
}

fn anchor(file: &str, start: u32, end: u32) -> QueryLineAnchor {
    QueryLineAnchor {
        file: file.to_string(),
        start,
        end,
    }
}

fn set_aside(span: &str, files: &[&str]) -> QuerySetAsideMatch {
    QuerySetAsideMatch {
        span: span.to_string(),
        files: files.iter().map(|f| f.to_string()).collect(),
    }
}

/// A recording stand-in for the caller's on-disk check.
struct Probe {
    on_disk: Vec<&'static str>,
    asked: RefCell<Vec<String>>,
}

impl Probe {
    fn new(on_disk: &[&'static str]) -> Probe {
        Probe {
            on_disk: on_disk.to_vec(),
            asked: RefCell::new(Vec::new()),
        }
    }
    fn exists(&self, rel: &str) -> bool {
        self.asked.borrow_mut().push(rel.to_string());
        self.on_disk.contains(&rel)
    }
    fn asked(&self, rel: &str) -> bool {
        self.asked.borrow().iter().any(|a| a == rel)
    }
}

/// A recording stand-in for the caller's symbol-to-files lookup.
struct Lookup {
    defs: HashMap<&'static str, Vec<&'static str>>,
    asked: RefCell<Vec<String>>,
}

impl Lookup {
    fn new(defs: &[(&'static str, &[&'static str])]) -> Lookup {
        Lookup {
            defs: defs.iter().map(|(s, f)| (*s, f.to_vec())).collect(),
            asked: RefCell::new(Vec::new()),
        }
    }
    fn files(&self, symbol: &str) -> Vec<String> {
        self.asked.borrow_mut().push(symbol.to_string());
        self.defs
            .get(symbol)
            .map(|f| f.iter().map(|p| p.to_string()).collect())
            .unwrap_or_default()
    }
    fn asked(&self) -> Vec<String> {
        self.asked.borrow().clone()
    }
}

fn with_probe(q: &str, probe: &Probe) -> QueryPathExtraction {
    let exists = |rel: &str| probe.exists(rel);
    let opts = QueryPathOptions {
        exists_on_disk: Some(&exists),
        ..QueryPathOptions::default()
    };
    extract_query_paths(q, &index(), &opts)
}

fn with_lookup(q: &str, lookup: &Lookup) -> QueryPathExtraction {
    let files = |s: &str| lookup.files(s);
    let opts = QueryPathOptions {
        symbol_files: Some(&files),
        ..QueryPathOptions::default()
    };
    extract_query_paths(q, &shared(), &opts)
}

// --- resolution and stripping ---

#[test]
fn resolves_a_bracketed_sveltekit_path_and_strips_it() {
    let q = "auto-scroll logic in src/routes/m/projects/[id]/runs/[runId]/+page.svelte — atBottom tracking";
    let out = run(q);
    assert_eq!(
        out.pinned_files,
        vec!["src/routes/m/projects/[id]/runs/[runId]/+page.svelte"]
    );
    assert!(!out.stripped_query.contains("+page.svelte"));
    assert!(!out.stripped_query.contains("runId"));
    assert!(out.stripped_query.contains("atBottom tracking"));
    assert!(out.unresolved_path_spans.is_empty());
}

#[test]
fn pins_multiple_named_files_in_appearance_order() {
    let q = "compare src/routes/m/projects/[id]/chat/[scope]/+page.svelte and src/routes/m/projects/[id]/runs/[runId]/+page.svelte";
    assert_eq!(
        run(q).pinned_files,
        vec![
            "src/routes/m/projects/[id]/chat/[scope]/+page.svelte",
            "src/routes/m/projects/[id]/runs/[runId]/+page.svelte"
        ]
    );
}

#[test]
fn resolves_a_route_group_path() {
    let out = run("read src/routes/(protected)/chat-window/+page.svelte");
    assert_eq!(
        out.pinned_files,
        vec!["src/routes/(protected)/chat-window/+page.svelte"]
    );
}

#[test]
fn resolves_an_absolute_path_by_walking_suffixes() {
    let out = run("fix /home/dev/beads-live-dashboard/src/lib/chat-manager.ts");
    assert_eq!(out.pinned_files, vec![CHAT]);
}

#[test]
fn resolves_a_unique_basename_and_a_partial_path() {
    assert_eq!(run("see chat-manager.ts").pinned_files, vec![CHAT]);
    assert_eq!(
        run("see stores/sqlite-store.ts").pinned_files,
        vec!["src/lib/stores/sqlite-store.ts"]
    );
}

#[test]
fn strips_wrapping_punctuation_and_line_references() {
    assert_eq!(
        run("the bug (see `src/lib/chat-manager.ts:243`).").pinned_files,
        vec![CHAT]
    );
    assert_eq!(
        run("regression at src/lib/task-runner-manager.ts#L88-L120").pinned_files,
        vec!["src/lib/task-runner-manager.ts"]
    );
}

#[test]
fn treats_an_over_ambiguous_basename_as_unresolved() {
    let out = run("why do all +page.svelte files flash");
    assert!(out.pinned_files.is_empty());
    assert_eq!(out.unresolved_path_spans, vec!["+page.svelte"]);
    assert_eq!(out.stripped_query, "why do all files flash");
}

#[test]
fn strips_and_reports_a_clearly_path_shaped_span_that_matches_nothing() {
    let out = run("crash in src/routes/gone/missing-page.svelte on load");
    assert!(out.pinned_files.is_empty());
    assert_eq!(
        out.unresolved_path_spans,
        vec!["src/routes/gone/missing-page.svelte"]
    );
    assert_eq!(out.stripped_query, "crash in on load");
}

#[test]
fn leaves_slash_bearing_non_paths_alone() {
    let q = "does gen_server:call/2 block and/or timeout";
    assert_eq!(run(q), passthrough(q));
}

#[test]
fn dedupes_a_path_named_twice_and_honors_max_pins() {
    assert_eq!(
        run("src/lib/chat-manager.ts wraps src/lib/chat-manager.ts").pinned_files,
        vec![CHAT]
    );
    let opts = QueryPathOptions {
        max_pins: Some(1),
        ..QueryPathOptions::default()
    };
    let capped = extract_query_paths(
        "src/lib/chat-manager.ts src/lib/task-runner-manager.ts",
        &index(),
        &opts,
    );
    assert_eq!(capped.pinned_files, vec![CHAT]);
}

#[test]
fn matches_case_insensitively_but_returns_the_indexed_spelling() {
    assert_eq!(run("SRC/LIB/CHAT-MANAGER.TS").pinned_files, vec![CHAT]);
}

#[test]
fn passes_through_untouched_when_nothing_resolves() {
    let q = "plain prose question about scrolling";
    assert_eq!(run(q), passthrough(q));
    assert_eq!(run("  "), passthrough("  "));
    let none = extract_query_paths("src/lib/chat-manager.ts", &[], &QueryPathOptions::default());
    assert_eq!(none, passthrough("src/lib/chat-manager.ts"));
}

// --- extension-less kebab basenames ---

#[test]
fn pins_the_file_a_bare_kebab_basename_names() {
    let out = run("background-image-table Source column");
    assert_eq!(
        out.pinned_files,
        vec!["src/components/training-set-page/background-image-table.tsx"]
    );
    assert_eq!(out.stripped_query, "Source column");
    assert!(out.unresolved_path_spans.is_empty());
}

#[test]
fn resolves_with_no_slash_or_extension_anywhere() {
    let out = run("TrainingSetPage train modal library-page-layout AddToTrainingSetModal usage");
    assert_eq!(out.pinned_files, vec!["src/pages/library-page-layout.tsx"]);
    assert_eq!(
        out.stripped_query,
        "TrainingSetPage train modal AddToTrainingSetModal usage"
    );
}

#[test]
fn pins_every_named_file_in_a_mixed_dotted_and_kebab_query() {
    let out = run("add-to-training-set training-set-page-background-images backgrounds.ts background-image-table Source column");
    assert_eq!(
        out.pinned_files,
        vec![
            "src/api/job-manager/backgrounds.ts",
            "src/components/modal/add-to-training-set/add-to-training-set.tsx",
            "src/components/training-set-page/training-set-page-background-images.tsx",
            "src/components/training-set-page/background-image-table.tsx",
        ]
    );
    assert_eq!(out.stripped_query, "Source column");
}

#[test]
fn leaves_kebab_prose_and_hot_stems_untouched() {
    let q = "how does cross-call dedup make explore non-blocking";
    assert_eq!(run(q), passthrough(q));
    let q = "refactor the user-profile rendering";
    assert_eq!(run(q), passthrough(q));
}

#[test]
fn pins_all_files_sharing_a_stem_within_budget() {
    assert_eq!(
        run("generic-modal close behavior").pinned_files,
        vec!["src/x/generic-modal.tsx", "src/y/generic-modal.tsx"]
    );
}

#[test]
fn kebab_matching_is_case_insensitive_and_strips_wrapping() {
    assert_eq!(
        run("see `Background-Image-Table`.").pinned_files,
        vec!["src/components/training-set-page/background-image-table.tsx"]
    );
}

#[test]
fn stems_drop_only_the_last_extension() {
    assert_eq!(
        run("training-set-page props flow").pinned_files,
        vec!["src/components/training-set-page/training-set-page.tsx"]
    );
    assert_eq!(
        run("what does the pre-commit hook run").pinned_files,
        vec!["scripts/pre-commit"]
    );
}

#[test]
fn skips_consumed_tokens_and_dedupes_a_file_named_both_ways() {
    let out = run("src/lib/chat-manager.ts vs chat-manager internals");
    assert_eq!(out.pinned_files, vec![CHAT]);
    assert_eq!(out.stripped_query, "vs internals");
}

#[test]
fn explicit_paths_win_the_shared_max_pins_budget() {
    let opts = QueryPathOptions {
        max_pins: Some(1),
        ..QueryPathOptions::default()
    };
    let out = extract_query_paths(
        "background-image-table then src/lib/chat-manager.ts",
        &index(),
        &opts,
    );
    assert_eq!(out.pinned_files, vec![CHAT]);
    assert_eq!(out.stripped_query, "background-image-table then");
}

// --- dotless slashed spans, decided on disk (#1830) ---

#[test]
fn reports_a_dotless_path_on_disk_but_not_indexed() {
    let p = Probe::new(&["scripts/deploy"]);
    let out = with_probe("why does scripts/deploy fail on release", &p);
    assert!(out.pinned_files.is_empty());
    assert_eq!(out.unresolved_path_spans, vec!["scripts/deploy"]);
    assert_eq!(out.stripped_query, "why does fail on release");
    assert!(p.asked("scripts/deploy"));
}

#[test]
fn leaves_the_dotless_span_alone_without_a_predicate() {
    let q = "why does scripts/deploy fail on release";
    assert_eq!(run(q), passthrough(q));
}

#[test]
fn asks_about_and_or_and_input_output_and_leaves_them() {
    let p = Probe::new(&["scripts/deploy"]);
    let q = "does gen_server:call/2 block and/or timeout";
    assert_eq!(with_probe(q, &p), passthrough(q));
    assert!(p.asked("and/or"));
    let q = "trace the input/output buffering path";
    assert_eq!(with_probe(q, &p), passthrough(q));
    assert!(p.asked("input/output"));
}

#[test]
fn still_reports_a_dotted_span_not_on_disk() {
    let p = Probe::new(&[]);
    let out = with_probe("crash in src/routes/gone/missing-page.svelte on load", &p);
    assert_eq!(
        out.unresolved_path_spans,
        vec!["src/routes/gone/missing-page.svelte"]
    );
    assert_eq!(out.stripped_query, "crash in on load");
}

#[test]
fn pins_an_indexed_dotless_path_without_asking() {
    let p = Probe::new(&["scripts/pre-commit"]);
    let out = with_probe("what does scripts/pre-commit run", &p);
    assert_eq!(out.pinned_files, vec!["scripts/pre-commit"]);
    assert!(out.unresolved_path_spans.is_empty());
    assert!(!p.asked("scripts/pre-commit"));
}

// --- line anchors ---

#[test]
fn keeps_a_line_suffix_as_an_anchor() {
    assert_eq!(
        run(&format!("body of {CHAT}:776")).line_anchors,
        vec![anchor(CHAT, 776, 776)]
    );
    assert_eq!(
        run(&format!("see {CHAT}:12-40")).line_anchors,
        vec![anchor(CHAT, 12, 40)]
    );
    assert_eq!(
        run("regression at src/lib/task-runner-manager.ts#L88-L120").line_anchors,
        vec![anchor("src/lib/task-runner-manager.ts", 88, 120)]
    );
}

#[test]
fn binds_a_prose_line_range_to_the_path_and_removes_it() {
    let out = run(&format!("{CHAT} lines 900-1003 flushQueue tail"));
    assert_eq!(out.line_anchors, vec![anchor(CHAT, 900, 1003)]);
    assert_eq!(out.stripped_query, "flushQueue tail");
}

#[test]
fn accepts_the_other_spellings_agents_write() {
    let expect = vec![anchor(CHAT, 900, 1003)];
    assert_eq!(
        run(&format!("lines 900 to 1003 of {CHAT}")).line_anchors,
        expect
    );
    assert_eq!(run(&format!("L900-L1003 in {CHAT}")).line_anchors, expect);
    assert_eq!(
        run(&format!("{CHAT} line 42")).line_anchors,
        vec![anchor(CHAT, 42, 42)]
    );
    assert_eq!(run(&format!("{CHAT} 900-1003")).line_anchors, expect);
    assert_eq!(
        run(&format!("{CHAT} (lines 1003-900)")).line_anchors,
        expect
    );
    assert_eq!(run(&format!("{CHAT} lines 900–1003")).line_anchors, expect);
    assert_eq!(run(&format!("{CHAT} lines 900..1003")).line_anchors, expect);
}

#[test]
fn binds_each_range_to_its_nearest_path() {
    let out = run(&format!(
        "{CHAT} lines 10-20 and src/lib/task-runner-manager.ts lines 30-40"
    ));
    assert_eq!(
        out.line_anchors,
        vec![
            anchor(CHAT, 10, 20),
            anchor("src/lib/task-runner-manager.ts", 30, 40)
        ]
    );
}

#[test]
fn leaves_line_numbers_alone_without_a_single_path() {
    assert!(run("flushQueue lines 900-1003").line_anchors.is_empty());
    assert!(run(&format!("{CHAT} retries 3 times"))
        .line_anchors
        .is_empty());
    let two = run("generic-modal.tsx:40");
    assert_eq!(two.pinned_files.len(), 2);
    assert!(two.line_anchors.is_empty());
    // Zero and numbers past a million are no line numbers.
    assert!(run(&format!("{CHAT}:0")).line_anchors.is_empty());
    assert!(run(&format!("{CHAT} lines 2000000"))
        .line_anchors
        .is_empty());
}

#[test]
fn dedupes_the_same_anchor() {
    let out = run(&format!("{CHAT}:5 and {CHAT}:5"));
    assert_eq!(out.line_anchors, vec![anchor(CHAT, 5, 5)]);
}

// --- same-named files, narrowed by named symbols ---

#[test]
fn pins_only_the_match_defining_a_named_symbol() {
    let l = Lookup::new(&[
        ("clampedInt", &[REGISTRY]),
        ("cursorStyleToString", &[REGISTRY]),
    ]);
    let out = with_lookup("editorOptions.ts clampedInt cursorStyleToString", &l);
    assert_eq!(out.pinned_files, vec![REGISTRY]);
    assert_eq!(
        out.set_aside_matches,
        vec![set_aside("editorOptions.ts", &[HELPER])]
    );
    assert_eq!(out.stripped_query, "clampedInt cursorStyleToString");
    assert_eq!(l.asked(), vec!["clampedInt", "cursorStyleToString"]);
}

#[test]
fn narrows_a_shared_kebab_stem_the_same_way() {
    let l = Lookup::new(&[("GenericModalFooter", &["src/y/generic-modal.tsx"])]);
    let out = with_lookup("generic-modal GenericModalFooter", &l);
    assert_eq!(out.pinned_files, vec!["src/y/generic-modal.tsx"]);
    assert_eq!(
        out.set_aside_matches,
        vec![set_aside("generic-modal", &["src/x/generic-modal.tsx"])]
    );
}

#[test]
fn pins_every_match_when_none_or_all_define_a_named_symbol() {
    let none = Lookup::new(&[("clampedInt", &[CHAT])]);
    let out = with_lookup("editorOptions.ts clampedInt", &none);
    assert_eq!(out.pinned_files, vec![REGISTRY, HELPER]);
    assert!(out.set_aside_matches.is_empty());
    assert_eq!(none.asked(), vec!["clampedInt"]);
    let both = Lookup::new(&[("EditorOptions", &[HELPER, REGISTRY])]);
    let out = with_lookup("editorOptions.ts EditorOptions", &both);
    assert_eq!(out.pinned_files, vec![REGISTRY, HELPER]);
    assert!(out.set_aside_matches.is_empty());
}

#[test]
fn does_not_let_a_bare_english_word_pick_a_file() {
    let l = Lookup::new(&[
        ("options", &[HELPER]),
        ("close", &["src/x/generic-modal.tsx"]),
    ]);
    assert_eq!(
        with_lookup("editorOptions.ts options", &l).pinned_files,
        vec![REGISTRY, HELPER]
    );
    assert_eq!(
        with_lookup("generic-modal close behavior", &l).pinned_files,
        vec!["src/x/generic-modal.tsx", "src/y/generic-modal.tsx"]
    );
    assert!(l.asked().is_empty());
}

#[test]
fn looks_a_qualified_token_up_as_written_and_reads_a_call_as_the_name() {
    let l = Lookup::new(&[
        ("EditorIntOption.clampedInt", &[REGISTRY]),
        ("cursorStyleFromString", &[REGISTRY]),
    ]);
    let out = with_lookup(
        "editorOptions.ts EditorIntOption.clampedInt `cursorStyleFromString()`",
        &l,
    );
    assert_eq!(out.pinned_files, vec![REGISTRY]);
    assert_eq!(
        l.asked(),
        vec!["EditorIntOption.clampedInt", "cursorStyleFromString"]
    );
}

#[test]
fn resolves_a_basename_shared_past_the_budget_when_one_match_defines_the_symbol() {
    let l = Lookup::new(&[("UserProfileCard", &["src/c/user-profile.tsx"])]);
    let out = with_lookup("user-profile UserProfileCard", &l);
    assert_eq!(out.pinned_files, vec!["src/c/user-profile.tsx"]);
    assert_eq!(
        out.set_aside_matches,
        vec![set_aside(
            "user-profile",
            &[
                "src/a/user-profile.tsx",
                "src/b/user-profile.tsx",
                "src/d/user-profile.tsx"
            ]
        )]
    );
    let l = Lookup::new(&[(
        "ChatScroller",
        &["src/routes/(protected)/chat-window/+page.svelte"],
    )]);
    let dotted = with_lookup("+page.svelte ChatScroller", &l);
    assert_eq!(
        dotted.pinned_files,
        vec!["src/routes/(protected)/chat-window/+page.svelte"]
    );
    assert!(dotted.unresolved_path_spans.is_empty());
}

#[test]
fn keeps_an_over_budget_span_ambiguous_when_the_symbols_do_not_narrow_it_enough() {
    let l = Lookup::new(&[(
        "PageHeader",
        &[
            "src/routes/m/projects/[id]/runs/[runId]/+page.svelte",
            "src/routes/m/projects/[id]/chat/[scope]/+page.svelte",
            "src/routes/m/projects/[id]/+page.svelte",
            "src/routes/(protected)/chat-window/+page.svelte",
        ],
    )]);
    let out = with_lookup("why do all +page.svelte PageHeader files flash", &l);
    assert!(out.pinned_files.is_empty());
    assert_eq!(out.unresolved_path_spans, vec!["+page.svelte"]);
    assert!(out.set_aside_matches.is_empty());
    let kebab = with_lookup("refactor the user-profile rendering", &l);
    assert!(kebab.pinned_files.is_empty());
    assert_eq!(kebab.stripped_query, "refactor the user-profile rendering");
}

#[test]
fn binds_a_line_anchor_once_the_span_narrows_to_one_file() {
    let l = Lookup::new(&[("clampedInt", &[REGISTRY])]);
    let out = with_lookup("editorOptions.ts:1291 clampedInt", &l);
    assert_eq!(out.pinned_files, vec![REGISTRY]);
    assert_eq!(out.line_anchors, vec![anchor(REGISTRY, 1291, 1291)]);
}

#[test]
fn does_not_report_a_file_also_named_by_its_full_path() {
    let l = Lookup::new(&[("clampedInt", &[REGISTRY])]);
    let out = with_lookup(&format!("editorOptions.ts clampedInt {HELPER}"), &l);
    assert_eq!(out.pinned_files, vec![REGISTRY, HELPER]);
    assert!(out.set_aside_matches.is_empty());
}

#[test]
fn never_looks_anything_up_for_a_span_matching_one_file() {
    let l = Lookup::new(&[("ChatManager", &[CHAT])]);
    let out = with_lookup("chat-manager.ts ChatManager", &l);
    assert_eq!(out.pinned_files, vec![CHAT]);
    assert!(l.asked().is_empty());
}
