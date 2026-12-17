// codechi:test zut
use super::own_lines_bind::own_lines_bind;

#[test]
fn a_plain_declaration_binds() {
    // 4fdda779 callback-synthesizer.ts:2277-2283: `const Card = vi.fn()` in a test callback.
    assert!(own_lines_bind("Card", "it('x', () => {\n  const Card = vi.fn();\n  render(<Card />);\n});"));
    assert!(own_lines_bind("Card", "let  Card;"));
}

#[test]
fn a_pattern_element_a_longer_name_or_a_longer_keyword_does_not_bind() {
    // 4fdda779 callback-synthesizer.ts:2283: `\b(?:const|let|var)\s+NAME\b(?!\s*[,\]}])`.
    assert!(!own_lines_bind("Card", "let Card, Other;"));
    assert!(!own_lines_bind("Card", "const CardList = 1;"));
    assert!(!own_lines_bind("Card", "myconst Card = 1;"));
    assert!(!own_lines_bind("Card", "const { Card } = x;"));
}
