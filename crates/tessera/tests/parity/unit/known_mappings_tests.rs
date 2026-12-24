// codechi:test zut
use crate::known_mappings::known_mappings;
use crate::normalise_text::normalise_text;
use crate::read_known_differences::read_known_differences;

#[test]
fn known_mappings_fills_the_version_placeholder_at_any_version() {
    let rows = read_known_differences(include_str!("../known-differences.tsv")).unwrap();
    for (version, expected, status) in [
        (
            "1.0.0",
            [
                ("v1.0.0 (extraction ", "v1.6.2 (extraction "),
                (r#""version":"1.0.0""#, r#""version":"1.6.2""#),
                (r#""builtWithVersion":"1.0.0""#, r#""builtWithVersion":"1.6.2""#),
            ],
            "**Running Ting:** v1.0.0 (extraction 28)\n",
        ),
        (
            "2.3.4",
            [
                ("v2.3.4 (extraction ", "v1.6.2 (extraction "),
                (r#""version":"2.3.4""#, r#""version":"1.6.2""#),
                (r#""builtWithVersion":"2.3.4""#, r#""builtWithVersion":"1.6.2""#),
            ],
            "**Running Ting:** v2.3.4 (extraction 28)\n",
        ),
    ] {
        let mappings = known_mappings(&rows, version);
        for (from, to) in expected {
            assert!(mappings.contains(&(from.into(), to.into())), "{version}: {from}");
        }
        assert!(
            mappings
                .iter()
                .all(|(from, to)| !from.contains("{version}") && !to.contains("{version}")),
            "{version}"
        );
        if version == "2.3.4" {
            assert!(mappings.iter().all(|(from, _)| !from.contains("1.0.0")));
        }
        assert_eq!(
            normalise_text(status, &mappings),
            "**Running CodeGraph:** v1.6.2 (extraction 28)\n"
        );
    }
}
