// codechi:test zut
use super::plain_mods::plain_mods;

// fork 4fdda779 name-matcher.ts:9848-9855
#[test]
fn zut_plain_declarations_count_and_path_declarations_do_not() {
    let text = "mod a;\npub(crate) mod r#b;\n#[path = \"x.rs\"]\n#[cfg(unix)]\npub mod c;\n#[cfg_attr(docsrs, path = \"d.rs\")] mod d;\n";
    let got: Vec<String> = plain_mods(text).into_iter().collect();
    assert_eq!(got, ["a", "b"]);
}

// fork 4fdda779 name-matcher.ts:9853
#[test]
fn zut_inline_modules_are_not_plain_declarations() {
    assert!(plain_mods("mod tests { fn t() {} }\n").is_empty());
}
