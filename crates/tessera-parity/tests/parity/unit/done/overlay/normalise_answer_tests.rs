use crate::done::overlay::normalise_answer;

fn zut_normalise_answer() {
    for (case, text, root, want) in [
        ("a path under the root", "at /w/repos/wt/src/m1.rs:3", "/w/repos/wt", "at <root>/src/m1.rs:3\n"),
        ("the root itself, twice", "/w/repos/wt and /w/repos/wt", "/w/repos/wt", "<root> and <root>\n"),
        ("a root given with a trailing slash", "/w/repos/wt/src/a.rs or /w/repos/wt", "/w/repos/wt/",
            "<root>/src/a.rs or <root>\n"),
        ("another root is kept", "/w/repos/fresh/src/a.rs", "/w/repos/wt", "/w/repos/fresh/src/a.rs\n"),
        ("a node's stamp is a token", "{\"filePath\": \"/w/repos/wt/a.rs\", \"updatedAt\": 1796678308895}",
            "/w/repos/wt", "{\"filePath\": \"<root>/a.rs\", \"updatedAt\":<N>}\n"),
    ] {
        assert_eq!(normalise_answer(text, root), want, "{case}");
    }
}

case_table! {
    zut_normalise_answer,
}
