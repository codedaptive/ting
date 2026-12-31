// codechi:test zut
use crate::done::lineage::mode_verdict;

#[test]
fn zut_mode_verdict() {
    let plain = [("ting", "plain-4"), ("ting", "plain-8"), ("ting", "plain-9")];
    let given = [("ting", "given-4")];
    let large = [
        ("ting", "plain-4"),
        ("large", "plain-8"),
        ("large", "plain-9"),
        ("large", "plain-4"),
    ];
    for (layout, shapes, verdicts, want) in [
        ("plain", &plain[..], vec!["PASS", "PASS", "PASS"], "PASS"),
        ("plain", &plain[..], vec!["PASS", "FAIL", "PASS"], "FAIL"),
        ("plain", &plain[..], vec!["PASS", "PASS", "NOT READY"], "NOT READY"),
        (
            "plain",
            &[plain[0], plain[2]],
            vec!["PASS", "PASS"],
            "INCOMPLETE: not run in this run: ting-plain-8",
        ),
        (
            "plain",
            &plain[..1],
            vec!["PASS"],
            "INCOMPLETE: not run in this run: ting-plain-8, ting-plain-9",
        ),
        (
            "plain",
            &large[..],
            vec!["PASS", "NOT RUN", "NOT RUN", "NOT RUN"],
            "INCOMPLETE: not run in this run: moot-plain-4, moot-plain-8, moot-plain-9, \
             ting-plain-8, ting-plain-9",
        ),
        (
            "plain",
            &large[1..],
            vec!["NOT RUN", "NOT RUN", "NOT RUN"],
            "INCOMPLETE: not run in this run: moot-plain-4, moot-plain-8, moot-plain-9, \
             ting-plain-4, ting-plain-8, ting-plain-9",
        ),
        ("sparse", &[("ting", "sparse-4")], vec!["FAIL"], "FAIL"),
        ("given", &given[..], vec!["PASS"], "PASS"),
        ("given", &given[..], vec!["FAIL"], "FAIL"),
        ("given", &given[..], vec!["NOT READY"], "NOT READY"),
        ("given", &given[..], vec!["NOT RUN"], "NOT RUN"),
        ("given", &[], vec![], "INCOMPLETE: no given run"),
    ] {
        assert_eq!(mode_verdict(layout, shapes, &verdicts), want, "{layout} {shapes:?} {verdicts:?}");
    }
}
