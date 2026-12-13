use std::collections::BTreeMap;
use crate::scorecard::add_bands;

fn zut_add_bands() {
    for (case, mut total, part, want) in [
        ("shared and new keys", BTreeMap::from([(("high", false), (2, 3)), (("low", true), (1, 4))]),
            BTreeMap::from([(("high", false), (5, 7)), (("mid", true), (6, 8))]),
            BTreeMap::from([(("high", false), (7, 10)), (("low", true), (1, 4)), (("mid", true), (6, 8))])),
    ] {
        add_bands(&mut total, &part);
        assert_eq!(total, want, "{case}");
    }
}

case_table! {
    zut_add_bands,
}
