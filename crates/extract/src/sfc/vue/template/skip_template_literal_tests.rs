// codechi:test zut
use super::skip_template_literal;

fn skip(s: &[u8]) -> (usize, Vec<(usize, usize)>) {
    let mut subs = Vec::new();
    let end = skip_template_literal(s, 0, s.len(), &mut |a, b| subs.push((a, b)));
    (end, subs)
}

#[test]
fn reports_each_substitution_and_ends_past_the_backtick() {
    assert_eq!(skip(b"`#${index(n)}` x"), (14, vec![(4, 12)]));
    assert_eq!(skip(b"`${ {a: '}'} } ${b}`"), (20, vec![(3, 13), (17, 18)]));
}

#[test]
fn nested_literals_and_an_unclosed_one() {
    assert_eq!(skip(b"`${ `}` }`"), (10, vec![(3, 8)]));
    assert_eq!(skip(b"`open"), (5, vec![]));
}
