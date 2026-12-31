// codechi:test rit
use super::affected_walk::AffectedWalk;
use super::collect_affected_tests::collect_affected_tests;

/// Each file's dependents, with whether the step from each is certain.
fn graph(file: &str) -> Vec<(String, bool)> {
    let steps: &[(&str, bool)] = match file {
        "src" => &[("mid", true), ("z.test", true)],
        "mid" => &[("src", true), ("a.test", true), ("deep", true)],
        "deep" => &[("a.test", true), ("last.test", true)],
        "z.test" => &[("unreachable.test", true)],
        // `fuzzy.test` is reached only by an uncertain step; `both.test` by one directly and by a certain path
        // through `core_mid` one level deeper.
        "core" => &[("fuzzy.test", false), ("both.test", false), ("core_mid", true)],
        "core_mid" => &[("both.test", true)],
        "chain" => &[("link", true)],
        "link" => &[("end.test", true)],
        _ => &[],
    };
    steps.iter().map(|(path, certain)| ((*path).to_string(), *certain)).collect()
}

fn walk(tests: &[&str], traversed: usize, uncertain: &[&str], cut_short: bool) -> AffectedWalk {
    let owned = |paths: &[&str]| paths.iter().map(|path| (*path).to_string()).collect();
    AffectedWalk { levels: Default::default(), tests: owned(tests), traversed, uncertain: owned(uncertain), cut_short }
}

#[test]
fn zut_collect_affected_tests() {
    let all = ["a.test", "last.test", "z.test"];
    // (row, changed, max depth, expected walk, files whose dependents were asked, sorted)
    let rows: Vec<(&str, &[&str], f64, AffectedWalk, &[&str])> = vec![
        ("transitive, sorted, cycles counted once", &["src"], f64::NAN, walk(&all, 5, &[], false), &["deep", "mid", "src"]),
        ("depth 0 visits no dependent and is cut short", &["src"], 0.0, walk(&[], 0, &[], true), &["src"]),
        ("depth 1 lists direct dependents and is cut short", &["src"], 1.0, walk(&["z.test"], 2, &[], true), &["mid", "src"]),
        ("a changed test is listed and not walked", &["z.test"], f64::NAN, walk(&["z.test"], 0, &[], false), &[]),
        ("dependents counted once across changed files", &["src", "mid"], f64::NAN, walk(&all, 6, &[], false), &["deep", "mid", "src"]),
        ("a test reached only by an uncertain step is marked", &["core"], f64::NAN,
            walk(&["both.test", "fuzzy.test"], 3, &["fuzzy.test"], false), &["core", "core_mid"]),
        ("a certain path past the depth does not count", &["core"], 1.0,
            walk(&["both.test", "fuzzy.test"], 3, &["both.test", "fuzzy.test"], false), &["core", "core_mid"]),
        ("a changed test is never uncertain", &["core", "fuzzy.test"], f64::NAN,
            walk(&["both.test", "fuzzy.test"], 3, &[], false), &["core", "core_mid"]),
        ("cut short at the depth with a dependent unvisited", &["chain"], 1.0, walk(&[], 1, &[], true), &["chain", "link"]),
        ("not cut short when the depth reaches the end", &["chain"], 2.0, walk(&["end.test"], 2, &[], false), &["chain", "link"]),
        ("a NaN depth never cuts", &["chain"], f64::NAN, walk(&["end.test"], 2, &[], false), &["chain", "link"]),
    ];
    for (row, changed, max_depth, expected, expected_asked) in rows {
        let changed: Vec<String> = changed.iter().map(|path| (*path).to_string()).collect();
        let mut asked = Vec::new();
        let result = collect_affected_tests(&changed, max_depth, &|p| p.ends_with(".test"), &mut |p| {
            asked.push(p.to_string());
            graph(p)
        });
        asked.sort();
        assert_eq!(result, expected, "{row}");
        assert_eq!(asked, expected_asked, "{row}: each file asked once");
    }
}
