use super::*;

/// #982's minimal reproduction layout, as the extractor gives it: classes with their methods (qualified
/// `Class::method`), functions, and per file a file node.
pub(super) fn repro_982() -> Vec<Node> {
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

pub(super) fn is_helper(node: &Node) -> bool {
    node.name == "usage" && node.file_path.contains("optional-skills")
}

pub(super) fn rit_deprioritized_paths_rank_below_product_code_but_stay_findable_982() {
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
