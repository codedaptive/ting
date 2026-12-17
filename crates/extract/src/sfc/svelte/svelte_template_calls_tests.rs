// codechi:test zut
use super::svelte_template_calls;

fn calls(src: &[u8], covered: &[(u32, u32)]) -> Vec<(String, u32, u32)> {
    svelte_template_calls(src, covered, "component:c", "a.svelte").into_iter().map(|r| (r.reference_name, r.line, r.column)).collect()
}

#[test]
fn finds_calls_in_expressions_at_the_fork_s_column() {
    let src = b"<p class={cn('a', size(1))}>{obj.fmt(x)}</p>\n{#if ok(1)}{/if}\n{@html raw(1)}";
    assert_eq!(calls(src, &[]), [("cn".into(), 1, 9), ("size".into(), 1, 17), ("obj.fmt".into(), 1, 28)]);
}

#[test]
fn skips_covered_lines_and_control_words_and_reads_a_rune_from_its_word() {
    // `\b` does not hold before `$` after `{`, so `$state(1)` is read as `state` and is not a rune name.
    let src = b"<script>\n{f(1)}\n</script>\n{$state(1)} {each(x)} {g(2)}";
    assert_eq!(calls(src, &[(0, 2)]), [("state".into(), 4, 1), ("g".into(), 4, 22)]);
}
