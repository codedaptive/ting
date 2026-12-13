use super::*;

#[test]
fn destructuring_keeps_calls_in_scope_without_minting_local_nodes() {
    let source = "\npackage p\n\nclass C {\n    init { val q = initCall() }\n    val (a, b) = makePair()\n}\n\nval (t1, t2) = topMakePair()\n";
    let result = extract_tree_sitter("C.kt", source, &KotlinExtractor);
    for name in ["q", "a", "b", "t1", "t2"] {
        assert!(!result.nodes.iter().any(|n| n.name == name), "{name}");
    }
    assert_eq!(call_owners(&result, "initCall"), ["C"]);
    assert_eq!(call_owners(&result, "makePair"), ["C"]);
    assert_eq!(call_owners(&result, "topMakePair"), ["p"]);
}

#[test]
fn zit_kotlin_accessors_attribute_calls_to_property() {
    let source = "\npackage p\n\nclass C {\n    val sameLine: Int get() = compute()\n    val nextLine: Int\n        get() = compute()\n    var written: Int = 0\n        set(v) { store(v) }\n    private fun compute(): Int = 1\n    private fun store(v: Int) {}\n}\n";
    let result = extract_tree_sitter("C.kt", source, &KotlinExtractor);
    assert_eq!(call_owners(&result, "compute"), ["nextLine", "sameLine"]);
    assert_eq!(call_owners(&result, "store"), ["written"]);
    for name in ["sameLine", "nextLine", "written"] {
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Field && n.name == name));
    }
}

#[test]
fn zit_kotlin_property_initializer_calls_belong_to_property() {
    let source = "\npackage repro\n\nclass Repro {\n    private val fieldLambda: () -> Unit = { target() }\n    private val samField = Runnable { target() }\n    private val plain = target()\n    private val delegated by lazy { target() }\n    private val anonObject = object : Runnable { override fun run() { target() } }\n    fun directCall() { target() }\n    fun lambdaInMethod() { run { target() } }\n    private fun target() {}\n}\n";
    let result = extract_tree_sitter("Repro.kt", source, &KotlinExtractor);
    assert_eq!(call_owners(&result, "target"), ["delegated", "directCall", "fieldLambda", "lambdaInMethod", "plain", "run", "samField"]);
}

// src/extraction/languages/kotlin.ts:462
#[test]
fn zit_kotlin_classifies_interface_enum_and_class() {
    let source = "interface Drawable {\n    fun draw()\n}\nenum class Color {\n    RED, GREEN, BLUE\n}\ndata class DataK(val a: Int, val b: String)\n";
    let result = extract_tree_sitter("torture.kt", source, &KotlinExtractor);
    for (kind, name) in [(NodeKind::Interface, "Drawable"), (NodeKind::Enum, "Color"), (NodeKind::Class, "DataK")] {
        assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == name), "{name}");
    }
}

// src/extraction/languages/kotlin.ts:476
#[test]
fn zit_kotlin_extension_receiver_qualifies_function() {
    let source = "fun WidgetK.extend(n: Int): Int {\n    render()\n    return n\n}\n";
    let result = extract_tree_sitter("torture.kt", source, &KotlinExtractor);
    assert!(result.nodes.iter().any(|n| n.name == "extend" && n.qualified_name == "WidgetK::extend"));
}

#[test]
fn zit_kotlin_function_signature_and_return_type() {
    let source = "fun topLevel(x: Int, s: String): WidgetK {\n    return WidgetK(x)\n}\n";
    let result = extract_tree_sitter("torture.kt", source, &KotlinExtractor);
    let n = result.nodes.iter().find(|n| n.name == "topLevel").unwrap();
    assert_eq!(n.signature.as_deref(), Some("(x: Int, s: String): WidgetK"));
    assert_eq!(n.return_type.as_deref(), Some("WidgetK"));
}

#[test]
fn zit_kotlin_property_visibility() {
    let result = extract_tree_sitter("torture.kt", "private val hiddenTop = 1\ninternal var sharedTop = 2\n", &KotlinExtractor);
    assert_eq!(result.nodes.iter().find(|n| n.name == "hiddenTop").unwrap().visibility, Some(Visibility::Private));
    assert_eq!(result.nodes.iter().find(|n| n.name == "sharedTop").unwrap().visibility, Some(Visibility::Internal));
}

#[test]
fn zit_kotlin_expect_actual_decorators() {
    let expected = extract_tree_sitter("common/SystemProps.kt", "package demo.internal\n\nexpect fun systemProp(name: String): String?\n", &KotlinExtractor);
    let actual = extract_tree_sitter("jvm/SystemProps.kt", "package demo.internal\n\nactual fun systemProp(name: String): String? = System.getProperty(name)\n", &KotlinExtractor);
    let a = expected.nodes.iter().find(|n| n.kind == NodeKind::Function && n.name == "systemProp").unwrap();
    let b = actual.nodes.iter().find(|n| n.kind == NodeKind::Function && n.name == "systemProp").unwrap();
    assert!(a.decorators.as_ref().unwrap().iter().any(|d| d == "expect"));
    assert!(b.decorators.as_ref().unwrap().iter().any(|d| d == "actual"));
}

#[test]
fn zit_kotlin_new_syntax_rewrites_preserve_enclosing_methods() {
    let source = "package app\n\nclass Dialect(private val mode: Int) {\n    fun sql(value: Any?): String = when (value) {\n        is String if mode == 2 -> \"text\"\n        is Int if (\n            mode > 0\n        ) -> \"int\"\n        is Long -> if (mode == 1) \"long\" else \"big\"\n        else -> \"other\"\n    }\n\n    fun ranges(n: Int) {\n        for (i in 0..<n) println(i)\n    }\n\n    fun path(team: String) = $$\"?(@.user.team == $team)\"\n\n    fun adjust(body: Op<Boolean>?.() -> Op<Boolean>): Dialect = this\n\n    fun after(): Int = 1\n}\n\nclass Op<T>\n";
    let result = extract_tree_sitter("src/Dialect.kt", source, &KotlinExtractor);
    let mut methods: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Method).map(|n| n.qualified_name.as_str()).collect();
    methods.sort_unstable();
    assert_eq!(methods, ["app::Dialect::adjust", "app::Dialect::after", "app::Dialect::path", "app::Dialect::ranges", "app::Dialect::sql"]);
}

#[test]
fn zit_kotlin_split_constructor_rewrite_keeps_method_owner() {
    let source = "package okio\n\nexpect open class ByteString\n// Trusted internal constructor doesn't clone data.\ninternal constructor(data: ByteArray) : Comparable<ByteString> {\n  fun hex(): String\n  fun toByteArray(): ByteArray\n}\n";
    let result = extract_tree_sitter("src/commonMain/kotlin/okio/ByteString.kt", source, &KotlinExtractor);
    assert!(result.nodes.iter().any(|n| n.name == "hex" && n.qualified_name == "okio::ByteString::hex"));
}

#[test]
fn zit_kotlin_infix_e_call_preserves_enclosing_methods() {
    let source = "package app\n\ninfix fun Int.eq(other: Int): Boolean = this == other\n\nclass Ops {\n    fun same(a: Int, b: Int): Boolean = a eq b\n\n    fun found(id1: Int): Int = listOf(1).filter { it eq id1 }.single()\n}\n";
    let result = extract_tree_sitter("src/Ops.kt", source, &KotlinExtractor);
    let mut names: Vec<_> = result.nodes.iter().filter(|n| n.qualified_name.starts_with("app::Ops::")).map(|n| n.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["found", "same"]);
}
