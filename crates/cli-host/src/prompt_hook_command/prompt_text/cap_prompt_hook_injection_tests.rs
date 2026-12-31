// codechi:test zit
use super::cap_prompt_hook_injection::cap_prompt_hook_injection;
use super::claude_code_inline_hook_output_limit::CLAUDE_CODE_INLINE_HOOK_OUTPUT_LIMIT;
use super::prompt_hook_injection_max::PROMPT_HOOK_INJECTION_MAX;

#[test]
fn zut_limits_leave_inline_output_headroom() {
    assert_eq!(PROMPT_HOOK_INJECTION_MAX, 9_000);
    assert_eq!(CLAUDE_CODE_INLINE_HOOK_OUTPUT_LIMIT, 10_000);
    assert!(PROMPT_HOOK_INJECTION_MAX < CLAUDE_CODE_INLINE_HOOK_OUTPUT_LIMIT);
    assert!(CLAUDE_CODE_INLINE_HOOK_OUTPUT_LIMIT - PROMPT_HOOK_INJECTION_MAX >= 500);
}

#[test]
fn zut_short_and_exact_limit_payloads_are_unchanged() {
    assert_eq!(cap_prompt_hook_injection("hello", PROMPT_HOOK_INJECTION_MAX), "hello");
    assert_eq!(cap_prompt_hook_injection(&"x".repeat(9_000), PROMPT_HOOK_INJECTION_MAX), "x".repeat(9_000));
}

#[test]
fn zut_oversize_payload_has_explore_notice_and_fits_inline() {
    let over = "a".repeat(9_500);
    let out = cap_prompt_hook_injection(&over, PROMPT_HOOK_INJECTION_MAX);
    assert_eq!(out, format!("{}\n…(truncated; call explore for the rest)", "a".repeat(9_000)));
    assert!(out.encode_utf16().count() < over.encode_utf16().count());
    assert!(out.encode_utf16().count() < CLAUDE_CODE_INLINE_HOOK_OUTPUT_LIMIT);
}

#[test]
fn zut_cap_counts_utf16_units_and_never_splits_surrogate_pairs() {
    assert_eq!(cap_prompt_hook_injection("a😀b", 4), "a😀b");
    assert_eq!(cap_prompt_hook_injection("a😀b", 3), "a😀\n…(truncated; call explore for the rest)");
    assert_eq!(cap_prompt_hook_injection("a😀b", 2), "a\n…(truncated; call explore for the rest)");
    assert_eq!(cap_prompt_hook_injection("😀b", 1), "\n…(truncated; call explore for the rest)");
}
