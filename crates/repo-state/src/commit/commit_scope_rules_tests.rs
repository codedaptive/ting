use std::io::ErrorKind;

use super::commit_scope_rules::frame_rules;

#[test]
fn commit_scope_rules_preserve_rule_order_and_only_add_a_distinct_common_exclude() {
    let rules = [Ok(b"out/".to_vec()), Err(ErrorKind::NotFound.into()), Ok(vec![0xff, 1])];
    let listed = "rule\x004\0out/rule\0absent\0rule\0hex\0ff01";
    let rows = [
        ("no rules", Some(&[][..]), None, None, ""),
        ("listed rules", Some(&rules[..]), None, None, listed),
        ("same excludes", Some(&rules[..]), Some(&b"out/"[..]), Some(Ok(b"out/".to_vec())), listed),
        (
            "different excludes",
            Some(&rules[..]),
            Some(&b"out/"[..]),
            Some(Ok(b"gen".to_vec())),
            "rule\x004\0out/rule\0absent\0rule\0hex\0ff01common-exclude\x003\0gen",
        ),
        ("both absent", Some(&[][..]), None, Some(Err(ErrorKind::NotFound.into())), ""),
        ("unknown", None, None, None, "rules\0unknown\0"),
        (
            "unknown with fallback",
            None,
            None,
            Some(Err(ErrorKind::NotFound.into())),
            "rules\0unknown\0common-exclude\0absent\0",
        ),
    ];
    for (row, files, own, common, expected) in rows {
        assert_eq!(frame_rules(files, own, common), expected, "{row}");
    }
}
