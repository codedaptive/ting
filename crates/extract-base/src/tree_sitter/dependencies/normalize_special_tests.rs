// codechi:test zut
use super::test_support::normalized;
use ::shared::Language;
#[test]
fn java_reference_receivers_choose_class_scope_or_qualified_scope_not_arbitrary_objects() {
    assert_eq!(
        normalized(
            Language::Java,
            "class C { void f() { use(this::run); } }",
            "method_reference"
        ),
        ["this.run"]
    );
    assert_eq!(
        normalized(
            Language::Java,
            "class C { void f() { use(Other::run); } }",
            "method_reference"
        ),
        ["Other::run"]
    );
    assert!(normalized(
        Language::Java,
        "class C { void f() { use(object::run); } }",
        "method_reference"
    )
    .is_empty());
}

// Pinned (function-ref.ts normalizeSpecial case member_access_expression, 770-783): a C# member read keeps
// its name only when its receiver is `this`; any other receiver yields no candidate.
#[test]
fn recovery_u3_csharp_member_access_keeps_only_this_receiver_names() {
    assert_eq!(
        normalized(
            Language::Csharp,
            "class C { void f() { use(this.run); } }",
            "member_access_expression"
        ),
        ["run"]
    );
    assert!(normalized(
        Language::Csharp,
        "class C { void f() { use(other.run); } }",
        "member_access_expression"
    )
    .is_empty());
}

// Pinned (function-ref.ts normalizeSpecial case selector_expression, 711-732): a Go value path of identifiers
// keeps its dotted name; a receiver that is a call has no static path and yields nothing.
#[test]
fn recovery_u3_go_selector_values_keep_identifier_paths_and_drop_call_receivers() {
    assert_eq!(
        normalized(
            Language::Go,
            "package p\nfunc run() { use(a.b.c) }",
            "selector_expression"
        ),
        ["a.b.c"]
    );
    assert!(normalized(
        Language::Go,
        "package p\nfunc run() { use(f().Handle) }",
        "selector_expression"
    )
    .is_empty());
}

// Pinned (function-ref.ts normalizeSpecial case call, 733-746): `method(:sym)` names a method only with exactly one symbol
// argument; a second symbol makes the registration ambiguous and names nothing.
#[test]
fn recovery_u3_ruby_method_with_two_symbols_names_no_callback() {
    assert!(normalized(Language::Ruby, "method(:a, :b)", "call").is_empty());
}

// Pinned (function-ref.ts RUBY_HOOK_RE 304 and isRubyHookCall 306-308, case simple_symbol 829-840): a `skip_` prefixed hook, a named hook macro and
// `validate` each register their symbol as this class's method.
#[test]
fn recovery_u3_ruby_skip_and_named_hook_symbols_name_this_methods() {
    assert_eq!(
        normalized(Language::Ruby, "skip_before_action :verify", "simple_symbol"),
        ["this.verify"]
    );
    assert_eq!(
        normalized(Language::Ruby, "helper_method :current_user", "simple_symbol"),
        ["this.current_user"]
    );
    assert_eq!(
        normalized(Language::Ruby, "validate :name", "simple_symbol"),
        ["this.name"]
    );
}

// Pinned (function-ref.ts normalizeValue unwrap, 597-606; cFamilySpec unwrap map 154):
// only an address-of operand is unwrapped; a dereference names nothing, and `&ns::fn` keeps its qualified name.
#[test]
fn recovery_u3_c_family_address_of_unwraps_and_dereference_names_nothing() {
    assert_eq!(normalized(Language::C, "void f(void) { g(&p); }", "pointer_expression"), ["p"]);
    assert!(normalized(Language::C, "void f(void) { g(*p); }", "pointer_expression").is_empty());
    assert_eq!(
        normalized(Language::Cpp, "void f() { g(&ns::fn); }", "pointer_expression"),
        ["ns::fn"]
    );
}

// Pinned (function-ref.ts normalizeSpecial case attribute 758-769): a Python attribute value keeps its dotted
// path with skipGate; a call receiver has no static path and names nothing.
#[test]
fn recovery_u3_python_attribute_values_keep_dotted_paths_and_drop_call_receivers() {
    assert_eq!(normalized(Language::Python, "register(obj.method)", "attribute"), ["obj.method"]);
    assert!(normalized(Language::Python, "register(f().method)", "attribute").is_empty());
}

// Pinned (function-ref.ts normalizeSpecial case member_expression 747-757): a TS member value names a candidate only
// for a `this` receiver; `obj.method` names nothing.
#[test]
fn recovery_u3_ts_member_values_name_only_this_receivers() {
    assert_eq!(normalized(Language::Typescript, "register(this.m);", "member_expression"), ["this.m"]);
    assert!(normalized(Language::Typescript, "register(obj.m);", "member_expression").is_empty());
}
