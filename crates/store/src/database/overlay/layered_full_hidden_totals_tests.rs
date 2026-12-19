mod integration {
    use ::shared::{EdgeKind, Language, NodeKind};

    use super::super::hidden_totals::HiddenTotals;
    use super::super::overlay_fixture_tests::fixture;

    #[test]
    fn full_hidden_totals_include_duplicates_and_overrides() {
        let f = fixture("full-hidden-totals");
        assert_eq!(f.layer.full_hidden_totals().unwrap(), HiddenTotals {
            nodes: [(NodeKind::Function, 2)].into(),
            edges: [(EdgeKind::Calls, 3), (EdgeKind::References, 1)].into(),
            files: [(Language::Typescript, 2)].into(),
            parsed_files: [(Language::Typescript, 2)].into(),
            parsed: [(Language::Typescript, 2)].into(),
            pending: 2,
        });
    }
}
