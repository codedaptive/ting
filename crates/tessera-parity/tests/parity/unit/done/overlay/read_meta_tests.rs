use std::collections::BTreeMap;

use crate::done::overlay::read_meta;

fn zut_read_meta() {
    for (case, text, want) in [
        ("rows, an empty value, a blank line", "index_state|complete\n\nfold_in_under_way|\n",
            vec![("fold_in_under_way", ""), ("index_state", "complete")]),
        ("a value holding '|'", "k|a|b\n", vec![("k", "a|b")]),
        ("empty text", "", vec![]),
    ] {
        let want: BTreeMap<String, String> = want.into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        assert_eq!(read_meta(text), want, "{case}");
    }
}

case_table! {
    zut_read_meta,
}
