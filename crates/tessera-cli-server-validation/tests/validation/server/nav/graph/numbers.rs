use super::*;

/// `callees source` (three callees) with `limit_args`: the JSON's top-level callee names, `limit` and `truncated`
/// (the one definition says the same), its raw text, and the text answer.
fn callees_with(limit_args: &[&str]) -> (Vec<String>, Value, Value, String, String) {
    let p = &small();
    let (out, raw) = json_text(p, "callees", "source", limit_args);
    let group = &out["definitions"][0];
    assert_eq!(names(&group["callees"]), names(&out["callees"]), "{limit_args:?}");
    assert_eq!((&group["limit"], &group["truncated"]), (&out["limit"], &out["truncated"]), "{limit_args:?}");
    assert_eq!((&out["total"], &group["total"]), (&json!(3), &json!(3)), "{limit_args:?}");
    let listed = names(&out["callees"]).into_iter().map(String::from).collect();
    (listed, out["limit"].clone(), out["truncated"].clone(), raw, text(p, "callees", "source", limit_args))
}

pub(super) fn validation_a_zero_or_negative_limit_slices_as_javascript_does() {
    let head = "\nCallees of \"source\"";
    // (args, how many slice(0, limit) keeps of the three, the JSON limit)
    for (args, kept, limit) in [
        (vec!["-l", "0"], 0, json!(0)),
        (vec!["-l", "-0"], 0, json!(0)),
        (vec!["-l", "-1"], 2, json!(-1)),
        (vec!["--limit", "-5"], 0, json!(-5)),
    ] {
        let (got, got_limit, truncated, _, human) = callees_with(&args);
        assert_eq!(got, callee_names(kept), "{args:?}");
        assert_eq!((got_limit, truncated), (limit, json!(true)), "{args:?}: total > limit");
        assert_eq!(
            human,
            format!("{head} ({kept} of 3):\n\n{SOURCE_HEAD}{}Showing {kept} of 3; pass --limit 3 to widen.\n", callee_rows(kept)),
            "{args:?}"
        );
    }
}

pub(super) fn validation_a_nan_limit_lists_nothing_prints_null_and_is_not_truncated() {
    for args in [vec!["-l", "abc"], vec!["--limit=x1"], vec!["-l", "-"]] {
        let (got, limit, truncated, raw, human) = callees_with(&args);
        assert!(got.is_empty(), "{args:?}");
        assert_eq!((limit, truncated), (Value::Null, json!(false)), "{args:?}");
        assert!(raw.contains("\"limit\": null,"), "{args:?}: {raw}");
        assert_eq!(human, format!("\nCallees of \"source\" (3):\n\n{SOURCE_HEAD}"), "{args:?}");
    }
}

pub(super) fn validation_an_empty_limit_is_the_default_and_parse_int_reads_a_leading_integer() {
    for (args, limit) in [(vec!["--limit="], 20usize), (vec!["-l", "2.9"], 2), (vec!["-l", " 2"], 2), (vec!["-l", "2abc"], 2)] {
        let (got, got_limit, _, _, _) = callees_with(&args);
        assert_eq!(got_limit, json!(limit), "{args:?}");
        assert_eq!(got.len(), limit.min(3), "{args:?}");
    }
}

pub(super) fn validation_an_overflowing_limit_is_infinity_listed_in_full_and_printed_as_null() {
    let huge = format!("1{}", "0".repeat(400));
    for args in [vec!["-l".to_string(), huge.clone()], vec![format!("--limit=-{huge}")]] {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let (got, limit, truncated, raw, human) = callees_with(&args);
        assert_eq!(limit, Value::Null, "{args:?}");
        assert!(raw.contains("\"limit\": null,"), "{raw}");
        if args[0] == "-l" {
            assert_eq!((got.len(), truncated), (3, json!(false)));
            assert_eq!(got, callee_names(3));
            let expected = format!(
                "\nCallees of \"source\" (3):\n\n{SOURCE_HEAD}{}", callee_rows(3)
            );
            assert_eq!(human.trim_end_matches('\n'), expected.trim_end_matches('\n'));
        } else {
            assert_eq!((got.len(), truncated), (0, json!(true)));
            assert!(human.ends_with("Showing 0 of 3; pass --limit 3 to widen.\n"), "{human}");
        }
    }
}

pub(super) fn validation_a_huge_finite_limit_prints_javascripts_digits() {
    for (digits, printed) in [("99999999999999999999", "100000000000000000000"), ("1000000000000000000000", "1e+21")] {
        let (got, _, truncated, raw, _) = callees_with(&["-l", digits]);
        assert_eq!((got.len(), truncated), (3, json!(false)), "{digits}");
        assert!(raw.contains(&format!("\"limit\": {printed},")), "{digits}: {raw}");
    }
}

/// `impact f0` on the chain with `args`: the JSON's `depth` (raw text too) and node count.
fn chain_impact(args: &[&str]) -> (Value, u64, String) {
    let (out, raw) = json_text(&small(), "impact", "f0", args);
    (out["depth"].clone(), out["nodeCount"].as_u64().unwrap(), raw)
}

pub(super) fn validation_impact_depth_is_clamped_to_one_through_ten() {
    let huge = format!("1{}", "0".repeat(400));
    for (args, depth) in [
        (vec![], 2u64),
        (vec!["--depth="], 2),
        (vec!["-d", "0"], 1),
        (vec!["-d", "-3"], 1),
        (vec!["-d", "-0"], 1),
        (vec!["-d", "4"], 4),
        (vec!["-d", "99"], 10),
        (vec!["-d", huge.as_str()], 10),
    ] {
        // The chain: f0 and the `depth` functions above it.
        let (got, count, _) = chain_impact(&args);
        assert_eq!((got, count), (json!(depth), depth + 1), "{args:?}");
    }
}

pub(super) fn validation_a_nan_impact_depth_walks_the_default_depth_of_two() {
    // A known difference from the fork, for an argument no valid use sends: the fork's Math.min(Math.max(NaN, 1), 10)
    // is NaN, `depth >= NaN` never stops its walk (traversal.ts:88) and it prints null; the CLI passes no depth to the
    // impact tool, which walks its default depth of 2 and prints it.
    for args in [vec!["-d", "abc"], vec!["--depth=deep"]] {
        let (depth, count, raw) = chain_impact(&args);
        assert_eq!((depth, count), (json!(2), 3), "{args:?}: f0 and the two functions above it");
        assert!(raw.contains("\"depth\": 2,"), "{raw}");
    }
    let human = text(&small(), "impact", "f0", &["-d", "abc"]);
    assert!(human.starts_with("\nImpact of changing \"f0\" — 3 affected symbols:\n\n"), "{human}");
}
