// codechi:test rit
//! `search_nodes` over a real index and its sidecar, porting the fork's tests: `search-field-filters.test.ts`
//! whole (limits 1/2/10, offset paging, non-ASCII, `%`/`_`, OR/AND, empty), the #982 ranking
//! (`deprioritize-config.test.ts`), `name-lookup-index.test.ts` (ASCII-only fold), `fts5-fallback.test.ts` (no
//! sidecar), plus a sync seen through the sidecar. The nodes are written as the
//! fork's extractor would give them for each fixture's sources (a file node, then the file's symbols).

#[path = "search_raw_kind.rs"]
mod search_raw_kind;

use std::sync::Arc;

use ::shared::Node;
use ::shared::NodeKind as K;
use ::search::search::rank::exact_name_supplement;
use ::search::search::rank::Candidate;
use ::search::search::rank::CandidateFilters;
use ::search::search::rank::SearchOptions;

use crate::search_index::{sym, SearchIndex};

/// A file node and one function node per name, ids `file:<path>` and `function:<path>#<name>`.
fn file_with(path: &str, functions: &[String]) -> Vec<Node> {
    let base = path.rsplit('/').next().unwrap_or(path);
    let mut nodes = vec![sym(&format!("file:{path}"), K::File, base, path, path)];
    nodes.extend(functions.iter().map(|name| {
        let mut n = sym(
            &format!("function:{path}#{name}"),
            K::Function,
            name,
            name,
            path,
        );
        n.signature = Some(format!("{name}(): void"));
        n
    }));
    nodes
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

/// The fixture of `search-field-filters.test.ts`.
fn field_filter_nodes() -> Vec<Node> {
    let spellings = (0..64u32).map(|mask| {
        let tail: String = "etUser"
            .chars()
            .enumerate()
            .map(|(i, c)| {
                if mask & (1 << i) != 0 {
                    c.to_ascii_uppercase()
                } else {
                    c.to_ascii_lowercase()
                }
            })
            .collect();
        format!("G{tail}")
    });
    let noise: Vec<String> = (0..120)
        .map(|i| format!("authenticate{i}"))
        .chain(["authenticate".to_string()])
        .chain((0..120).map(|i| format!("aaaNeedle{i}")))
        .chain(spellings)
        .chain((0..6).map(|i| format!("Ärger{i}")))
        .collect();
    let mut nodes = file_with("aaa/noise.ts", &noise);
    nodes.extend(file_with(
        "product/handler.ts",
        &strings(&[
            "authenticateUserHandler",
            "zzNeedleHandler",
            "zzzRareHandler",
            "getUser",
        ]),
    ));
    nodes.extend(file_with("Ünicode/straße.ts", &strings(&["Öffnen"])));
    nodes.extend(file_with("Ünicode/kelvin.ts", &strings(&["\u{212A}elvin"])));
    nodes.extend(file_with(
        "percent%/under_score/literal.ts",
        &strings(&["percent_name"]),
    ));
    nodes.extend(file_with(
        "percentX/underXscore/decoy.ts",
        &strings(&["percentXname"]),
    ));
    nodes
}

#[test]
fn rit_field_filters_find_what_they_ask_for_at_every_limit_from_every_source() {
    let mut index = SearchIndex::new("rank-filters-limits", &field_filter_nodes(), true);
    for limit in [1, 2, 10] {
        // Full-text search.
        assert_eq!(
            index.names("authenticate path:product/", limit, 0),
            ["authenticateUserHandler"]
        );
        assert_eq!(
            index.names("authenticate name:userhandler", limit, 0),
            ["authenticateUserHandler"]
        );
        // Substring search, when the full-text search finds nothing.
        assert_eq!(
            index.names("needle path:product/", limit, 0),
            ["zzNeedleHandler"]
        );
        // The typo fallback, past 64 spellings as near as `getUser`.
        assert_eq!(index.names("getUsar path:product/", limit, 0), ["getUser"]);
        // Filters alone.
        assert_eq!(
            index.names("kind:function name:zzzRareHandler", limit, 0),
            ["zzzRareHandler"]
        );
    }
}

#[test]
fn rit_field_filters_page_with_an_offset_through_what_they_let_through() {
    let mut index = SearchIndex::new("rank-filters-paging", &field_filter_nodes(), true);
    let mut all = index.names("kind:function path:product/", 10, 0);
    all.sort();
    assert_eq!(
        all,
        [
            "authenticateUserHandler",
            "getUser",
            "zzNeedleHandler",
            "zzzRareHandler"
        ]
    );
    let mut pages: Vec<String> = Vec::new();
    for offset in 0..4 {
        let page = index.names("kind:function path:product/", 1, offset);
        assert_eq!(page.len(), 1, "offset {offset}");
        pages.extend(page);
    }
    pages.sort();
    assert_eq!(pages, all);
    assert!(index.names("kind:function path:product/", 1, 4).is_empty());
    assert_ne!(
        index.names("kind:function", 1, 1),
        index.names("kind:function", 1, 0)
    );
}

#[test]
fn rit_field_filters_fold_non_ascii_case_and_take_percent_and_underscore_literally() {
    let mut index = SearchIndex::new("rank-filters-literal", &field_filter_nodes(), true);
    assert_eq!(
        index.names("kind:function path:ünicode/ name:öffnen", 10, 0),
        ["Öffnen"]
    );
    assert_eq!(
        index.names("kind:function name:kelvin", 1, 0),
        ["\u{212A}elvin"]
    );
    assert_eq!(
        index.names("kind:function path:percent%/", 10, 0),
        ["percent_name"]
    );
    assert_eq!(
        index.names("kind:function path:under_score/", 10, 0),
        ["percent_name"]
    );
    assert_eq!(
        index.names("kind:function name:percent_", 10, 0),
        ["percent_name"]
    );
}

#[test]
fn rit_field_filters_or_within_a_family_and_and_across() {
    let mut index = SearchIndex::new("rank-filters-or-and", &field_filter_nodes(), true);
    let mut both = index.names(
        "kind:function path:product/ path:ünicode/ name:zzzrare name:öffnen",
        10,
        0,
    );
    both.sort();
    assert_eq!(both, ["zzzRareHandler", "Öffnen"]);
    assert!(index
        .names("kind:function path:product/ name:öffnen", 10, 0)
        .is_empty());
}

#[test]
fn rit_field_filters_nothing_passes_gives_nothing_and_no_filters_leave_the_search_alone() {
    let mut index = SearchIndex::new("rank-filters-empty", &field_filter_nodes(), true);
    for query in [
        "authenticate path:absent/",
        "authenticate name:nosuchhandler",
        "kind:function path:absent/",
        "authenticate path:ünicode/",
        "authenticate name:öffnen",
        "needle path:percent%/",
        "getUsar path:percent%/",
    ] {
        assert!(index.names(query, 100, 0).is_empty(), "{query}");
    }
    assert_eq!(
        index.names("authenticate", 3, 0),
        ["authenticate", "authenticate0", "authenticate1"]
    );
}

/// #982's minimal reproduction layout, as the extractor gives it: classes with their methods (qualified
/// `Class::method`), functions, and per file a file node.
fn repro_982() -> Vec<Node> {
    let class = |path: &str, name: &str, methods: &[&str]| {
        let base = path.rsplit('/').next().unwrap();
        let mut nodes = vec![
            sym(&format!("file:{path}"), K::File, base, path, path),
            sym(&format!("class:{name}"), K::Class, name, name, path),
        ];
        nodes.extend(methods.iter().map(|m| {
            let qualified = format!("{name}::{m}");
            let mut n = sym(
                &format!("method:{qualified}"),
                K::Method,
                m,
                &qualified,
                path,
            );
            n.signature = Some(format!("{m}()"));
            n
        }));
        nodes
    };
    let mut nodes = class(
        "apps/desktop/statusbar/StatusBar.ts",
        "DesktopStatusBar",
        &["render", "refresh", "mount"],
    );
    nodes.extend(class(
        "apps/desktop/statusbar/StatusBarController.ts",
        "StatusBarController",
        &["constructor", "show"],
    ));
    let mut meter = class(
        "apps/desktop/context/ContextWindowMeter.ts",
        "ContextWindowMeter",
        &["read", "recompute"],
    );
    meter.extend(
        file_with(
            "apps/desktop/context/ContextWindowMeter.ts",
            &strings(&["estimateTokens"]),
        )
        .into_iter()
        .skip(1),
    );
    nodes.extend(meter);
    nodes.extend(file_with(
        "apps/desktop/context/format.ts",
        &strings(&["formatTokens"]),
    ));
    nodes.extend(file_with(
        "gateway/server/server.ts",
        &strings(&["startServer"]),
    ));
    nodes.extend(file_with(
        "packages/core/util/strings.ts",
        &strings(&["slugify"]),
    ));
    for skill in ["bodyfat", "nutrition"] {
        nodes.extend(file_with(
            &format!("optional-skills/{skill}/scripts/{skill}_calc.ts"),
            &strings(&["usage"]),
        ));
    }
    nodes
}

const QUERY_982: &str = "desktop status bar context window usage";

fn is_helper(node: &Node) -> bool {
    node.name == "usage" && node.file_path.contains("optional-skills")
}

#[test]
fn rit_deprioritized_paths_rank_below_product_code_but_stay_findable_982() {
    let mut index = SearchIndex::new("rank-982", &repro_982(), true);
    let plain = SearchOptions {
        limit: 20,
        ..SearchOptions::default()
    };
    let results = index.search(QUERY_982, &plain);
    assert!(results.len() >= 2);
    assert!(
        results[..2].iter().all(|r| is_helper(&r.node)),
        "control: the helpers lead without deprioritize"
    );
    let damped = SearchOptions {
        deprioritized: Some(Arc::new(|path: &str| path.starts_with("optional-skills/"))),
        ..plain.clone()
    };
    let results = index.search(QUERY_982, &damped);
    let first_product = results
        .iter()
        .position(|r| !is_helper(&r.node))
        .expect("a product hit");
    let first_helper = results.iter().position(|r| is_helper(&r.node));
    assert!(first_helper.is_none_or(|h| first_product < h));
    assert!(index
        .search("usage", &damped)
        .iter()
        .any(|r| is_helper(&r.node)));
    let score = |index: &mut SearchIndex, options: &SearchOptions| {
        index
            .search("slugify", options)
            .into_iter()
            .find(|r| r.node.name == "slugify")
            .map(|r| r.score)
    };
    assert_eq!(score(&mut index, &damped), score(&mut index, &plain));
    let targeted = index.search("bodyfat calc usage", &damped);
    assert!(targeted[0]
        .node
        .file_path
        .contains("optional-skills/bodyfat"));
}

#[test]
fn rit_exact_names_fold_ascii_case_only() {
    let mut nodes: Vec<Node> = (0..300)
        .map(|i| {
            sym(
                &format!("filler-{i}"),
                K::Function,
                &format!("filler{i}Symbol"),
                "q",
                &format!("src/pkg{}/f{i}.ts", i % 7),
            )
        })
        .collect();
    nodes.push(sym(
        "hr-1",
        K::Function,
        "handleRequest",
        "handleRequest",
        "src/server/router.ts",
    ));
    nodes.push(sym(
        "hr-2",
        K::Function,
        "HandleRequest",
        "HandleRequest",
        "src/server/legacy.ts",
    ));
    nodes.push(sym(
        "uni-2",
        K::Function,
        "Ünïcodeloader",
        "Ünïcodeloader",
        "src/i18n/b.ts",
    ));
    let mut index = SearchIndex::new("rank-lower-name", &nodes, true);
    let found: Vec<String> = index
        .search("HandleRequest", &SearchOptions::default())
        .into_iter()
        .map(|r| r.node.id)
        .collect();
    assert!(found.contains(&"hr-1".to_string()) && found.contains(&"hr-2".to_string()));
    index.catalog.refresh(&index.store).unwrap();
    let supplement = |query: &str, catalog| {
        let mut results = vec![Candidate {
            id: "seed".into(),
            score: 1.0,
        }];
        exact_name_supplement(catalog, query, &CandidateFilters::default(), &mut results, &|ids| {
            index.store.nodes_by_ids(ids).map_err(|err| err.to_string())
        }).unwrap();
        results
            .into_iter()
            .skip(1)
            .map(|c| c.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(supplement("ÜnïcodeLOADER", &index.catalog), ["uni-2"]);
    assert!(supplement("ünïcodeloader", &index.catalog).is_empty());
}

#[test]
fn rit_without_a_sidecar_the_search_is_like_then_fuzzy() {
    let nodes = file_with("src/auth.ts", &strings(&["signInWithGoogle", "getUser"]));
    let mut index = SearchIndex::new("rank-no-fts", &nodes, false);
    assert!(index.reader.is_none());
    assert_eq!(index.names("signIn", 10, 0), ["signInWithGoogle"]);
    assert_eq!(index.names("getUsre", 10, 0), ["getUser"]);
    assert!(index.names("x", 10, 0).is_empty());
}

#[test]
fn rit_a_synced_file_is_seen_and_its_old_hits_are_gone() {
    let mut nodes = file_with("src/a.ts", &strings(&["alphaOld"]));
    nodes.extend(file_with("src/b.ts", &strings(&["alphaKept"])));
    let mut index = SearchIndex::new("rank-sync", &nodes, true);
    assert_eq!(index.names("alpha", 10, 0), ["alphaOld", "alphaKept"]);
    index.replace_file("src/a.ts", &file_with("src/a.ts", &strings(&["alphaNew"])));
    let mut found = index.names("alpha", 10, 0);
    found.sort();
    assert_eq!(found, ["alphaKept", "alphaNew"]);
    assert!(index.names("alphaold", 10, 0).is_empty());
}

#[test]
fn rit_equal_scores_order_by_path() {
    let files = ["z.ts", "m.ts", "a.ts"];
    let nodes: Vec<Node> = files
        .iter()
        .flat_map(|f| {
            file_with(&format!("src/{f}"), &strings(&["handle"]))
                .into_iter()
                .skip(1)
        })
        .collect();
    let mut index = SearchIndex::new("rank-ties", &nodes, true);
    let paths: Vec<String> = index
        .search("handle", &SearchOptions::default())
        .into_iter()
        .map(|r| r.node.file_path)
        .collect();
    assert_eq!(paths, ["src/a.ts", "src/m.ts", "src/z.ts"]);
}
