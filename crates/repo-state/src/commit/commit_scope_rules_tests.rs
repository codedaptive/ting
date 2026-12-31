use super::scope_rules::frame_rules;

#[test]
fn commit_scope_rules_preserve_rule_order_and_only_add_a_distinct_common_exclude() {
    let rules = [Some(b"out/".to_vec()), None, Some(vec![0xff, 1])];
    let listed = "rule\x004\0out/rule\0absent\0rule\0hex\0ff01";
    let rows = [
        ("no rules", &[][..], None, None, ""),
        ("listed rules", &rules[..], None, None, listed),
        ("same excludes", &rules[..], Some(&b"out/"[..]), Some(Some(b"out/".to_vec())), listed),
        (
            "different excludes",
            &rules[..],
            Some(&b"out/"[..]),
            Some(Some(b"gen".to_vec())),
            "rule\x004\0out/rule\0absent\0rule\0hex\0ff01common-exclude\x003\0gen",
        ),
        ("both absent", &[][..], None, Some(None), ""),
    ];
    for (row, files, own, common, expected) in rows {
        assert_eq!(frame_rules(files, own, common), expected, "{row}");
    }
}
