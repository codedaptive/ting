// codechi:test rit
use std::collections::HashSet;

use super::cpp_macro_invocations;
use ::source_files::js::js_view;

fn calls(text: &str) -> Vec<(String, usize, usize, Vec<String>)> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let names = HashSet::from(["ACC".to_string()]);
    cpp_macro_invocations(&units, &js_view(&units), &names)
        .into_iter()
        .map(|c| (c.name, c.at, c.end, c.args.iter().map(|a| String::from_utf16_lossy(a)).collect()))
        .collect()
}

#[test]
fn splits_top_level_arguments_and_blanks_their_comments() {
    let text = "ACC(Foo, f(a, b), \"x,)\" /* c, */, int)\nACC /* gap */ (Bar,\n  g)";
    assert_eq!(
        calls(text),
        vec![
            ("ACC".into(), 0, 38, vec!["Foo".into(), " f(a, b)".into(), " \"x,)\"  ".into(), " int".into()]),
            ("ACC".into(), 39, 63, vec!["Bar".into(), "\n  g".into()]),
        ]
    );
}

#[test]
fn needs_a_paren_that_closes() {
    assert!(calls("ACC;\nACC(a, b").is_empty());
    assert_eq!(calls("ACC(a // x)\n)").len(), 1);
}
