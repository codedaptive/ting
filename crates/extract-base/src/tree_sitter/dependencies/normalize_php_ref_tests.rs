// codechi:test zut
use super::test_support::normalized;
use ::shared::Language;
#[test]
fn php_strings_require_a_core_callable_position() {
    assert_eq!(
        normalized(Language::Php, "<?php usort($a, 'compare');", "string"),
        ["compare"]
    );
    assert!(normalized(Language::Php, "<?php unknown('compare');", "string").is_empty());
    assert_eq!(
        normalized(
            Language::Php,
            "<?php use_callback([$this, 'run']);",
            "array_creation_expression"
        ),
        ["this.run"]
    );
}

// Pinned (function-ref.ts phpEnclosingCallName 854-866): a string inside a method call is not a core HOF argument,
// so it names nothing; a scoped `'Cls::m'` string in a core HOF position keeps its scope and skips the gate.
#[test]
fn recovery_u3_php_string_callables_need_a_function_call_and_keep_scoped_names() {
    assert!(normalized(Language::Php, "<?php $o->usort($a, 'compare');", "string").is_empty());
    assert_eq!(
        normalized(Language::Php, "<?php array_map('Foo::bar', $xs);", "string"),
        ["Foo::bar"]
    );
}
