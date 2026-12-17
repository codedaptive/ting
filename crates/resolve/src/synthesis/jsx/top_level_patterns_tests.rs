// codechi:test zit
use super::patterns_bind::patterns_bind;
use super::top_level_patterns::top_level_patterns;

const CODE: &str = "const { Title, Text } = Typography;\nfunction A() { const { Inner } = p; }\nconst [First] = x;";

#[test]
fn only_declarations_outside_every_brace_are_top_level() {
    // 4fdda779 callback-synthesizer.ts:2395-2418: refine's `const { Title, Text } = Typography`.
    assert_eq!(top_level_patterns(CODE), vec![(6, 20), (80, 86)]);
}

#[test]
fn a_top_level_pattern_binds_its_names_and_not_a_nested_ones() {
    // 4fdda779 callback-synthesizer.ts:2420-2431.
    let patterns = top_level_patterns(CODE);
    assert!(patterns_bind(CODE, &patterns, "Text"));
    assert!(patterns_bind(CODE, &patterns, "First"));
    assert!(!patterns_bind(CODE, &patterns, "Inner"));
    assert!(!patterns_bind(CODE, &patterns, "Typography"));
}

#[test]
fn a_keyword_inside_a_longer_word_opens_no_pattern() {
    // 4fdda779 callback-synthesizer.ts:2393: `\b(?:const|let|var)\s*[{[]`.
    assert_eq!(top_level_patterns("xconst { A } = b; outlet[0] = 1;"), vec![]);
}
