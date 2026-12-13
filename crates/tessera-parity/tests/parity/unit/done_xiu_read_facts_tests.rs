use std::collections::BTreeMap;

use crate::done::xiu::read_facts;

fn zut_read_facts() {
    for (case, text, want) in [
        (
            "keys, comments and blanks",
            "# facts\nversion\ttessera 0.1\n\ncall.a1_id.exit\t0\n",
            Some(vec![("call.a1_id.exit", "0"), ("version", "tessera 0.1")]),
        ),
        ("value with a tab", "repo\t/a\tb\n", Some(vec![("repo", "/a\tb")])),
        ("empty value", "tree.before\t\n", Some(vec![("tree.before", "")])),
        ("line without a tab", "version tessera\n", None),
    ] {
        let want: Option<BTreeMap<String, String>> =
            want.map(|pairs| pairs.into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect());
        assert_eq!(read_facts(text).ok(), want, "{case}");
    }
}

case_table! {
    zut_read_facts,
}
